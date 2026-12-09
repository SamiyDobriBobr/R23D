use macroquad::prelude::*;

mod game;
mod net;
mod sfx;

use game::*;
use net::*;
use sfx::SfxKind;

// ============================ Константы ============================

const MOUSE_SENS: f32 = 0.0022;
const PITCH_LIMIT: f32 = 1.5;
const FALL_DEATH_Y: f32 = -25.0;
const BULLET_SPEED: f32 = 45.0;
const BULLET_RADIUS: f32 = 0.12;
const BULLET_LIFE: f32 = 2.5;
const ENEMY_BULLET_SPEED: f32 = 12.0;
const ENEMY_BULLET_RADIUS: f32 = 0.22;
const ENEMY_BULLET_LIFE: f32 = 4.0;
const ENEMY_RADIUS: f32 = 0.55;
const ENEMY_RANGE: f32 = 32.0;
const WALK_SPEED: f32 = 6.0;
const JUMP_VEL: f32 = 11.0;

const SKY: Color = Color::new(0.008, 0.01, 0.025, 1.0);
const ENEMY_BULLET_COLOR: Color = Color::new(1.0, 0.3, 0.45, 1.0);

/// Палитры цветов игроков (до 8 игроков на палитру)
const COLOR_PALETTES: [(&str, [Color; 8]); 3] = [
    (
        "Классика",
        [
            Color::new(0.3, 0.6, 1.0, 1.0),   // синий
            Color::new(1.0, 0.45, 0.3, 1.0),  // оранжевый
            Color::new(0.35, 0.9, 0.4, 1.0),  // зелёный
            Color::new(1.0, 0.3, 0.35, 1.0),  // красный
            Color::new(1.0, 0.85, 0.25, 1.0), // жёлтый
            Color::new(0.7, 0.4, 1.0, 1.0),   // фиолетовый
            Color::new(0.3, 0.9, 0.9, 1.0),   // бирюзовый
            Color::new(1.0, 0.5, 0.8, 1.0),   // розовый
        ],
    ),
    (
        "Неон",
        [
            Color::new(0.1, 0.9, 1.0, 1.0),
            Color::new(1.0, 0.1, 0.9, 1.0),
            Color::new(0.55, 1.0, 0.1, 1.0),
            Color::new(1.0, 0.35, 0.1, 1.0),
            Color::new(1.0, 1.0, 0.15, 1.0),
            Color::new(0.6, 0.3, 1.0, 1.0),
            Color::new(0.1, 1.0, 0.6, 1.0),
            Color::new(1.0, 0.6, 0.1, 1.0),
        ],
    ),
    (
        "Пастель",
        [
            Color::new(0.55, 0.75, 1.0, 1.0),
            Color::new(1.0, 0.7, 0.55, 1.0),
            Color::new(0.6, 0.95, 0.65, 1.0),
            Color::new(1.0, 0.6, 0.65, 1.0),
            Color::new(1.0, 0.95, 0.6, 1.0),
            Color::new(0.8, 0.65, 1.0, 1.0),
            Color::new(0.6, 0.95, 0.95, 1.0),
            Color::new(1.0, 0.75, 0.9, 1.0),
        ],
    ),
];

/// Возможные значения «раундов до победы» (u32::MAX = ∞)
const ROUNDS_OPTIONS: [u32; 6] = [1, 3, 5, 7, 20, u32::MAX];

/// Человекочитаемое число раундов: ∞ вместо u32::MAX
fn rounds_label(r: u32) -> String {
    if r == u32::MAX {
        "∞".to_string()
    } else {
        r.to_string()
    }
}

// ============================ Блум (пост-обработка) ============================

const BLOOM_VS: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying vec2 uv;
varying vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

/// Порог яркости: светится только яркое (пули, эффекты, вспышки).
fn bloom_fs(aspect: f32) -> String {
    format!(
        r#"#version 100
precision mediump float;
varying vec2 uv;
varying vec4 color;
uniform sampler2D Texture;
const float ASPECT = {aspect:.4};

vec3 bright(vec3 c) {{
    float l = dot(c, vec3(0.299, 0.587, 0.114));
    return c * smoothstep(0.5, 0.95, l);
}}

vec3 ring(vec2 p, float r) {{
    vec2 a = vec2(r / ASPECT, r);
    vec3 s = vec3(0.0);
    s += bright(texture2D(Texture, p + vec2( a.x, 0.0)).rgb);
    s += bright(texture2D(Texture, p + vec2( a.x*0.7071, a.y*0.7071)).rgb);
    s += bright(texture2D(Texture, p + vec2(0.0, a.y)).rgb);
    s += bright(texture2D(Texture, p + vec2(-a.x*0.7071, a.y*0.7071)).rgb);
    s += bright(texture2D(Texture, p + vec2(-a.x, 0.0)).rgb);
    s += bright(texture2D(Texture, p + vec2(-a.x*0.7071, -a.y*0.7071)).rgb);
    s += bright(texture2D(Texture, p + vec2(0.0, -a.y)).rgb);
    s += bright(texture2D(Texture, p + vec2( a.x*0.7071, -a.y*0.7071)).rgb);
    return s * 0.125;
}}

void main() {{
    // 3D-картинка в render target хранится «вверх ногами» относительно
    // экранной 2D-компоновки — переворачиваем по V
    vec2 fuv = vec2(uv.x, 1.0 - uv.y);
    vec3 base = texture2D(Texture, fuv).rgb * color.rgb;
    vec3 glow = ring(fuv, 0.003) * 0.35
              + ring(fuv, 0.008) * 0.18
              + ring(fuv, 0.018) * 0.08;
    gl_FragColor = vec4(base + glow * 1.1, 1.0);
}}
"#
    )
}

/// Затухающая polyline-история полёта пули (постоянный трассер).
struct Trail {
    id: u32,
    pts: Vec<Vec3>,
    color: Color,
    dead: bool,
    fade: f32,
}

/// Выпученные шар-глаза с широкими тёмными зрачками, смотрят по `fwd`.
/// `center` — центр тела-шарика, `r` — его радиус.
fn draw_eyes(center: Vec3, r: f32, fwd: Vec3) {
    let mut f = Vec3::new(fwd.x, 0.0, fwd.z);
    if f.length_squared() < 1e-4 {
        f = Vec3::new(0.0, 0.0, -1.0);
    }
    let f = f.normalize();
    let up = Vec3::new(0.0, 1.0, 0.0);
    let right = f.cross(up).normalize();
    let rw = r * 0.30; // радиус белков
    let rp = rw * 0.62; // широкий зрачок
    let base = center + f * (r * 0.78) + up * (r * 0.28);
    for side in [-1.0_f32, 1.0] {
        let ec = base + right * (side * r * 0.34);
        // белок (яркий — слегка светится)
        draw_sphere(ec, rw, None, WHITE);
        // зрачок, выпукло торчит вперёд
        let pc = ec + f * (rw * 0.50);
        draw_sphere(pc, rp, None, Color::new(0.04, 0.04, 0.07, 1.0));
    }
}

// ============================ Фазы ============================

#[derive(PartialEq, Clone, Copy)]
enum Phase {
    Menu,
    HostWait,
    ClientSearch,
    SpMapPick,
    SpFight,
    SpCards,
    SpGameOver,
    PvpFight,
    PvpRoundEnd,
    PvpMapPick,
    PvpCards,
    PvpMatchOver,
    Disconnected,
}

fn phase_code(p: Phase) -> u8 {
    match p {
        Phase::Menu => 0,
        Phase::HostWait => 1,
        Phase::ClientSearch => 2,
        Phase::SpMapPick => 3,
        Phase::SpFight => 4,
        Phase::SpCards => 5,
        Phase::SpGameOver => 6,
        Phase::PvpFight => 7,
        Phase::PvpRoundEnd => 8,
        Phase::PvpMapPick => 9,
        Phase::PvpCards => 10,
        Phase::PvpMatchOver => 11,
        Phase::Disconnected => 12,
    }
}

fn phase_from_code(c: u8) -> Phase {
    match c {
        7 => Phase::PvpFight,
        8 => Phase::PvpRoundEnd,
        9 => Phase::PvpMapPick,
        10 => Phase::PvpCards,
        11 => Phase::PvpMatchOver,
        _ => Phase::PvpFight,
    }
}

// ============================ Игра ============================

struct Game {
    role: Role,
    phase: Phase,
    net: Option<Net>,
    maps: Vec<MapDef>,
    map_idx: usize,
    platforms: Vec<Platform>,
    players: Vec<Player>,
    local_idx: usize,
    bullets: Vec<Bullet>,
    enemies: Vec<Enemy>,
    entities: Vec<Entity>,
    effects: Vec<Effect>,
    cards: Vec<Card>,
    wave: u32,
    kills: u32,
    sp_offers: Vec<usize>,
    round: u32,
    loser: u8,
    round_end_timer: f32,
    /// раундов до победы в матче (настраивается в меню, хост — авторитет)
    rounds_to_win: u32,
    /// индекс палитры цветов игроков
    palette_idx: usize,
    /// карты, предлагаемые проигравшему (выбирает только он)
    loser_offers: Vec<usize>,
    /// какой из 5 вариантов уже выбрал проигравший (-1 = нет)
    loser_pick: i8,
    /// защита от двойного срабатывания выбора карты в фазе выбора арены
    map_pick_armed: bool,
    was_blocking: [bool; MAX_PLAYERS],
    pvp_started: bool,
    client_pick: i8,
    paused: bool,
    grabbed: bool,
    last_mouse: Vec2,
    font: Font,
    font_bold: Font,
    time: f64,
    connect_arg: Option<String>,
    lan_ip: String,
    sfx: sfx::Sfx,
    /// полноэкранный режим (F11)
    fullscreen: bool,
    msg: String,
    // рендер в текстуру + блум
    scene_rt: RenderTarget,
    bloom_mat: Material,
    rt_size: (u32, u32),
    // постоянные трассеры пуль
    trails: Vec<Trail>,
    next_bullet_id: u32,
}

impl Game {
    fn new() -> Game {
        let font =
            load_ttf_font_from_bytes(include_bytes!("../assets/DejaVuSans.ttf")).unwrap_or_default();
        let font_bold = load_ttf_font_from_bytes(include_bytes!("../assets/DejaVuSans-Bold.ttf"))
            .unwrap_or_default();
        // аргумент: <ip> или --connect <ip>; --fullscreen — старт в полный экран
        let args: Vec<String> = std::env::args().collect();
        let start_fullscreen = args.iter().any(|a| a == "--fullscreen" || a == "-f");
        let connect_arg = if args.len() >= 3 && args[1] == "--connect" {
            Some(args[2].clone())
        } else if start_fullscreen {
            // первый аргумент, не являющийся флагом (без пути к программе)
            args[1..].iter().find(|a| *a != "--fullscreen" && *a != "-f").cloned()
        } else {
            args.get(1).cloned()
        };
        Game {
            role: Role::Single,
            phase: Phase::Menu,
            net: None,
            maps: maps(),
            map_idx: 0,
            platforms: Vec::new(),
            players: Vec::new(),
            local_idx: 0,
            bullets: Vec::new(),
            enemies: Vec::new(),
            entities: Vec::new(),
            effects: Vec::new(),
            cards: all_cards(),
            wave: 0,
            kills: 0,
            sp_offers: Vec::new(),
            round: 0,
            loser: 0,
            round_end_timer: 0.0,
            rounds_to_win: 3,
            palette_idx: 0,
            loser_offers: Vec::new(),
            loser_pick: -1,
            map_pick_armed: false,
            was_blocking: [false; MAX_PLAYERS],
            pvp_started: false,
            client_pick: -1,
            paused: false,
            grabbed: false,
            last_mouse: Vec2::ZERO,
            font,
            font_bold,
            time: 0.0,
            connect_arg,
            lan_ip: local_ip(),
            sfx: sfx::Sfx::empty(),
            fullscreen: start_fullscreen,
            msg: String::new(),
            scene_rt: {
                let (w, h) = (screen_width().max(1.0) as u32, screen_height().max(1.0) as u32);
                render_target_ex(
                    w,
                    h,
                    RenderTargetParams {
                        depth: true,
                        sample_count: 1,
                    },
                )
            },
            bloom_mat: {
                let a = screen_width() / screen_height().max(1.0);
                load_material(
                    ShaderSource::Glsl {
                        vertex: BLOOM_VS,
                        fragment: &bloom_fs(a),
                    },
                    MaterialParams::default(),
                )
                .expect("bloom shader compile failed")
            },
            rt_size: (
                screen_width().max(1.0) as u32,
                screen_height().max(1.0) as u32,
            ),
            trails: Vec::new(),
            next_bullet_id: 1,
        }
    }

    fn close_net(&mut self) {
        if let Some(mut net) = self.net.take() {
            net.send_bye();
        }
    }

    /// Пересоздаёт render target и материал блума при изменении размера окна.
    fn ensure_rt(&mut self) {
        let w = screen_width().max(1.0) as u32;
        let h = screen_height().max(1.0) as u32;
        if (w, h) == self.rt_size {
            return;
        }
        self.rt_size = (w, h);
        self.scene_rt = render_target_ex(
            w,
            h,
            RenderTargetParams {
                depth: true,
                sample_count: 1,
            },
        );
        self.bloom_mat = load_material(
            ShaderSource::Glsl {
                vertex: BLOOM_VS,
                fragment: &bloom_fs(w as f32 / h as f32),
            },
            MaterialParams::default(),
        )
        .expect("bloom shader compile failed");
    }

    fn next_id(&mut self) -> u32 {
        let id = self.next_bullet_id;
        self.next_bullet_id = self.next_bullet_id.wrapping_add(1);
        id
    }

    /// Ведёт историю полёта каждой пули (по id) и затухание мёртвых трасс.
    fn update_trails(&mut self, dt: f32) {
        const TRAIL_STEP_SQ: f32 = 0.25; // точка добавляется через 0.5 юнита
        const MAX_PTS: usize = 256;
        // новые/продолжающиеся трассы
        for b in self.bullets.iter() {
            match self.trails.iter_mut().find(|t| t.id == b.id && !t.dead) {
                Some(t) => {
                    if let Some(&last) = t.pts.last() {
                        if (b.pos - last).length_squared() > TRAIL_STEP_SQ {
                            t.pts.push(b.pos);
                            if t.pts.len() > MAX_PTS {
                                t.pts.remove(0);
                            }
                        }
                    } else {
                        t.pts.push(b.pos);
                    }
                }
                None => self.trails.push(Trail {
                    id: b.id,
                    pts: vec![b.pos],
                    color: self.bullet_color(b.from_player),
                    dead: false,
                    fade: 0.0,
                }),
            }
        }
        // мёртвые пули -> трасса начинает затухать
        for t in self.trails.iter_mut() {
            if t.dead {
                t.fade -= dt;
            } else if !self.bullets.iter().any(|b| b.id == t.id) {
                t.dead = true;
                t.fade = 1.2;
            }
        }
        self.trails.retain(|t| !t.dead || t.fade > 0.0);
    }

    // ============================ Кадр ============================

    fn frame(&mut self, dt: f32) {
        self.time = get_time();
        self.update_grab();

        // F11 — полноэкранный режим в любой момент
        if is_key_pressed(KeyCode::F11) {
            self.fullscreen = !self.fullscreen;
            set_fullscreen(self.fullscreen);
        }

        // --- сеть ---
        if self.net.is_some() {
            self.net.as_mut().unwrap().poll(self.time);
            let bye;
            let join_slot;
            let lost_slot;
            let full;
            let welcome;
            {
                let net = self.net.as_ref().unwrap();
                bye = if self.role == Role::Host {
                    false
                } else {
                    net.got_bye || net.disconnected_timeout(self.time, 5.0)
                };
                join_slot = net.joined_slot;
                lost_slot = net.lost_slot;
                full = net.got_full;
                welcome = net.got_welcome;
            }
            if bye {
                self.msg = "Соединение с хостом потеряно".to_string();
                self.close_net();
                self.net = None;
                self.phase = Phase::Disconnected;
            } else {
                if self.role == Role::Host {
                    // новый игрок подключился
                    if let Some(slot) = join_slot {
                        self.msg = format!("Игрок {} подключился", slot + 1);
                        self.sfx.play(SfxKind::Join);
                        if !self.pvp_started {
                            self.pvp_started = true;
                            self.start_pvp_match();
                        } else {
                            self.join_player(slot);
                        }
                    }
                    // игрок отключился — помечаем слот неактивным
                    if let Some(slot) = lost_slot {
                        self.msg = format!("Игрок {} отключился", slot + 1);
                        self.sfx.play(SfxKind::Hurt);
                        self.player_disconnected(slot);
                    }
                } else if welcome {
                    // получили слот и настройки матча от хоста (0 раундов = ∞)
                    let net = self.net.as_ref().unwrap();
                    self.local_idx = net.slot as usize;
                    self.rounds_to_win = if net.welcome_rounds == 0 { u32::MAX } else { net.welcome_rounds as u32 };
                    if (net.welcome_palette as usize) < COLOR_PALETTES.len() {
                        self.palette_idx = net.welcome_palette as usize;
                    }
                } else if full {
                    self.msg = "Сервер заполнен (макс. 8 игроков)".to_string();
                    self.close_net();
                    self.net = None;
                    self.role = Role::Single;
                    self.local_idx = 0;
                    self.phase = Phase::Menu;
                }
                if self.role == Role::Client && !self.net.as_ref().unwrap().connected {
                    self.net.as_mut().unwrap().client_maintain(self.time);
                }
            }
        }

        // клиент применяет последний снапшот до диспетчеризации фаз
        if self.role == Role::Client && self.net.is_some() {
            let snap = self.net.as_ref().unwrap().snapshot.clone();
            if !snap.is_empty() {
                self.apply_snapshot(&snap);
                // трассы клиент ведёт по позициям пуль из снапшота
                self.update_trails(dt);
            }
        }

        // --- диспетчер фаз ---
        match self.phase {
            Phase::Menu => self.update_menu(),
            Phase::HostWait => self.update_host_wait(),
            Phase::ClientSearch => self.update_client_search(),
            Phase::SpMapPick => self.update_sp_map_pick(),
            Phase::SpFight => self.update_sp_fight(dt),
            Phase::SpCards => self.update_sp_cards(),
            Phase::SpGameOver => self.update_sp_game_over(),
            Phase::PvpFight => {
                if self.role == Role::Host {
                    self.update_pvp_fight_host(dt);
                } else {
                    self.update_pvp_fight_client(dt);
                }
            }
            Phase::PvpRoundEnd => self.update_pvp_round_end(dt),
            Phase::PvpMapPick => {
                if self.role == Role::Host {
                    self.update_pvp_map_pick_host();
                } else {
                    self.update_client_picks();
                }
            }
            Phase::PvpCards => {
                if self.role == Role::Host {
                    self.update_pvp_cards_host();
                } else {
                    self.update_client_picks();
                }
            }
            Phase::PvpMatchOver => self.update_pvp_match_over(),
            Phase::Disconnected => self.update_disconnected(),
        }

        // хост рассылает снапшоты ПОСЛЕ симуляции — иначе вращение/позиция
        // врага в снапшоте отстают на кадр
        if self.role == Role::Host && self.pvp_started && self.net.is_some() {
            let snap = self.build_snapshot();
            self.net.as_mut().unwrap().send_snapshot(&snap);
        }

        // клиент: постоянный heartbeat-ввод во всех PVP-фазах
        // (иначе хост не получает пакетов 3с и рвёт соединение по таймауту)
        if self.role == Role::Client {
            let sending = matches!(
                self.phase,
                Phase::PvpFight
                    | Phase::PvpRoundEnd
                    | Phase::PvpMapPick
                    | Phase::PvpCards
                    | Phase::PvpMatchOver
            );
            if sending {
                let yaw = self.players.get(self.local_idx).map_or(0.0, |p| p.yaw);
                let pitch = self.players.get(self.local_idx).map_or(0.0, |p| p.pitch);
                let ni = NetInput {
                    keys: self.client_keys(),
                    yaw,
                    pitch,
                    pick: self.client_pick,
                };
                if let Some(net) = self.net.as_mut() {
                    net.send_input(&ni);
                }
            }
        }

        self.render();
    }

    // ============================ Мышь / ввод ============================

    fn update_grab(&mut self) {
        let want = self.phase == Phase::SpFight || self.phase == Phase::PvpFight;
        if want && !self.grabbed {
            self.grabbed = true;
            set_cursor_grab(true);
            show_mouse(false);
            let (x, y) = mouse_position();
            self.last_mouse = Vec2::new(x, y);
        } else if !want && self.grabbed {
            self.grabbed = false;
            set_cursor_grab(false);
            show_mouse(true);
        }
    }

    /// Обзор мышью для игрока idx; возвращает (yaw, pitch)
    fn read_mouse_look(&mut self, idx: usize) -> (f32, f32) {
        let (x, y) = mouse_position();
        let dx = x - self.last_mouse.x;
        let dy = y - self.last_mouse.y;
        self.last_mouse = Vec2::new(x, y);
        if !self.grabbed || idx >= self.players.len() {
            return (
                if idx < self.players.len() { self.players[idx].yaw } else { 0.0 },
                if idx < self.players.len() { self.players[idx].pitch } else { 0.0 },
            );
        }
        self.players[idx].yaw += dx * MOUSE_SENS;
        self.players[idx].pitch -= dy * MOUSE_SENS;
        self.players[idx].pitch = self.players[idx].pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT);
        (self.players[idx].yaw, self.players[idx].pitch)
    }

    /// Только клавиши (без мыши) — для heartbeat-пакета клиента
    fn client_keys(&self) -> u32 {
        let mut inp = Input::default();
        inp.fwd = is_key_down(KeyCode::W) || is_key_down(KeyCode::Up);
        inp.back = is_key_down(KeyCode::S) || is_key_down(KeyCode::Down);
        inp.left = is_key_down(KeyCode::A);
        inp.right = is_key_down(KeyCode::D);
        inp.run = is_key_down(KeyCode::LeftShift);
        inp.jump = is_key_down(KeyCode::Space);
        inp.shoot = is_mouse_button_down(MouseButton::Left);
        inp.block = is_mouse_button_down(MouseButton::Right);
        inp.to_bits()
    }

    fn read_local_input(&mut self) -> Input {
        let mut inp = Input::default();
        inp.fwd = is_key_down(KeyCode::W) || is_key_down(KeyCode::Up);
        inp.back = is_key_down(KeyCode::S) || is_key_down(KeyCode::Down);
        inp.left = is_key_down(KeyCode::A);
        inp.right = is_key_down(KeyCode::D);
        inp.run = is_key_down(KeyCode::LeftShift);
        inp.jump = if self.role == Role::Client {
            is_key_down(KeyCode::Space)
        } else {
            is_key_pressed(KeyCode::Space)
        };
        inp.shoot = is_mouse_button_down(MouseButton::Left);
        inp.block = is_mouse_button_down(MouseButton::Right);
        let (yaw, pitch) = self.read_mouse_look(self.local_idx);
        inp.yaw = yaw;
        inp.pitch = pitch;
        inp
    }

    // ============================ Меню ============================

    fn update_menu(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            std::process::exit(0);
        }
        if is_key_pressed(KeyCode::Key1) {
            self.sfx.play(SfxKind::Ui);
            self.phase = Phase::SpMapPick;
        }
        if is_key_pressed(KeyCode::Key2) {
            self.sfx.play(SfxKind::Ui);
            self.start_host();
        }
        if is_key_pressed(KeyCode::Key3) {
            self.sfx.play(SfxKind::Ui);
            self.start_client(None);
        }
        // настройки матча: Q/E — раундов до победы, C/V — палитра цветов
        if is_key_pressed(KeyCode::Q) {
            let i = ROUNDS_OPTIONS
                .iter()
                .position(|&r| r == self.rounds_to_win)
                .unwrap_or(1);
            self.rounds_to_win = ROUNDS_OPTIONS[i.saturating_sub(1)];
        }
        if is_key_pressed(KeyCode::E) {
            let i = ROUNDS_OPTIONS
                .iter()
                .position(|&r| r == self.rounds_to_win)
                .unwrap_or(1);
            self.rounds_to_win = ROUNDS_OPTIONS[(i + 1) % ROUNDS_OPTIONS.len()];
        }
        if is_key_pressed(KeyCode::C) {
            self.palette_idx = (self.palette_idx + COLOR_PALETTES.len() - 1) % COLOR_PALETTES.len();
        }
        if is_key_pressed(KeyCode::V) {
            self.palette_idx = (self.palette_idx + 1) % COLOR_PALETTES.len();
        }
    }

    fn update_host_wait(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            self.close_net();
            self.net = None;
            self.role = Role::Single;
            self.phase = Phase::Menu;
        }
    }

    fn update_client_search(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            self.close_net();
            self.net = None;
            self.role = Role::Single;
            self.local_idx = 0;
            self.phase = Phase::Menu;
        }
    }

    fn update_disconnected(&mut self) {
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
            self.net = None;
            self.role = Role::Single;
            self.local_idx = 0;
            self.players.clear();
            self.phase = Phase::Menu;
        }
    }
}

fn local_ip() -> String {
    match std::net::UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => {
            if s.connect("8.8.8.8:80").is_ok() {
                if let Ok(addr) = s.local_addr() {
                    return addr.ip().to_string();
                }
            }
            "127.0.0.1".to_string()
        }
        Err(_) => "127.0.0.1".to_string(),
    }
}
// ============================ Одиночная игра ============================

impl Game {
    fn start_sp(&mut self, map_idx: usize) {
        self.role = Role::Single;
        self.net = None;
        self.map_idx = map_idx.min(self.maps.len() - 1);
        self.platforms = self.maps[self.map_idx].platforms.clone();
        let (sp, yaw) = self.maps[self.map_idx].spawns[0];
        self.players = vec![Player::new(sp, yaw)];
        self.local_idx = 0;
        self.wave = 0;
        self.kills = 0;
        self.paused = false;
        self.bullets.clear();
        self.trails.clear();
        self.enemies.clear();
        self.entities.clear();
        self.effects.clear();
        self.start_wave();
        self.phase = Phase::SpFight;
    }

    fn start_wave(&mut self) {
        self.wave += 1;
        let count = (2 + self.wave).min(9);
        let hp = 18.0 + 14.0 * (self.wave - 1) as f32;
        let fire_cd = (2.2 - 0.12 * self.wave as f32).max(1.0);
        // платформы-кандидаты для спавна врагов (верхние площадки)
        let mut candidates: Vec<Vec3> = Vec::new();
        for plat in self.platforms.iter() {
            let top = plat.pos.y + plat.size.y * 0.5;
            if plat.size.y <= 1.2 && top >= 1.2 {
                candidates.push(Vec3::new(plat.pos.x, top, plat.pos.z));
            }
        }
        let colors = [
            RED,
            VIOLET,
            ORANGE,
            Color::new(0.9, 0.2, 0.6, 1.0),
            Color::new(0.2, 0.85, 0.85, 1.0),
        ];
        for _ in 0..count {
            let base = if candidates.is_empty() {
                Vec3::new(0.0, 2.0, 0.0)
            } else {
                candidates[rand::gen_range(0, candidates.len() - 1)]
            };
            let pos = Vec3::new(
                base.x + rand::gen_range(-1.0, 1.0),
                base.y + 2.3,
                base.z + rand::gen_range(-1.0, 1.0),
            );
            let axis = Vec3::new(
                rand::gen_range(-1.0, 1.0),
                rand::gen_range(-0.3, 0.3),
                rand::gen_range(-1.0, 1.0),
            )
                .normalize_or_zero();
            self.enemies.push(Enemy {
                pos,
                base: pos,
                axis,
                amp: rand::gen_range(0.8, 2.2),
                speed: rand::gen_range(0.6, 1.4),
                phase: rand::gen_range(0.0, 6.28),
                t: 0.0,
                hp,
                fire_timer: rand::gen_range(0.5, 2.0),
                fire_cd,
                hit_flash: 0.0,
                color: colors[rand::gen_range(0, colors.len() - 1)],
                poison_timer: 0.0,
                poison_dps: 0.0,
                slow_timer: 0.0,
                stun_timer: 0.0,
                silence_timer: 0.0,
            });
        }
    }

    fn update_sp_map_pick(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            self.phase = Phase::Menu;
            return;
        }
        for k in 1..=self.maps.len() {
            if is_key_pressed(key_code(k)) {
                self.start_sp(k - 1);
                return;
            }
        }
        // клик по карточкам карт
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let rects = map_pick_rects();
            for (i, r) in rects.iter().enumerate() {
                if mx >= r.0 && mx <= r.0 + r.2 && my >= r.1 && my <= r.1 + r.3 {
                    self.start_sp(i);
                    return;
                }
            }
        }
    }

    fn update_sp_fight(&mut self, dt: f32) {
        if self.paused {
            if is_key_pressed(KeyCode::Escape) {
                self.paused = false;
            }
            return;
        }
        if is_key_pressed(KeyCode::Escape) {
            self.paused = true;
            return;
        }
        let input = self.read_local_input();
        self.step_player(0, &input, dt, false);
        self.update_enemies(dt);
        self.update_bullets(dt);
        self.update_entities(dt);
        self.update_player_status(0, dt);
        self.update_auras(dt);
        self.update_effects(dt);
        if self.enemies.is_empty() && self.phase == Phase::SpFight {
            self.sp_offers = roll_offers(&self.cards, 5);
            self.phase = Phase::SpCards;
        }
    }

    fn update_sp_cards(&mut self) {
        for k in 1..=5 {
            if is_key_pressed(key_code(k)) {
                self.pick_sp_card(k - 1);
                return;
            }
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let rects = card_rects();
            for (i, r) in rects.iter().enumerate() {
                if mx >= r.0 && mx <= r.0 + r.2 && my >= r.1 && my <= r.1 + r.3 {
                    self.pick_sp_card(i);
                    return;
                }
            }
        }
    }

    fn pick_sp_card(&mut self, i: usize) {
        if i >= self.sp_offers.len() {
            return;
        }
        let ci = self.sp_offers[i];
        (self.cards[ci].apply)(&mut self.players[0]);
        self.players[0].owned.push(self.cards[ci].title);
        self.sfx.play(SfxKind::Card);
        self.start_wave();
        self.phase = Phase::SpFight;
    }

    fn update_sp_game_over(&mut self) {
        if is_key_pressed(KeyCode::R) {
            self.start_sp(self.map_idx);
        }
        if is_key_pressed(KeyCode::Escape) {
            self.phase = Phase::Menu;
        }
    }
}

fn key_code(k: usize) -> KeyCode {
    match k {
        1 => KeyCode::Key1,
        2 => KeyCode::Key2,
        3 => KeyCode::Key3,
        4 => KeyCode::Key4,
        5 => KeyCode::Key5,
        6 => KeyCode::Key6,
        7 => KeyCode::Key7,
        8 => KeyCode::Key8,
        9 => KeyCode::Key9,
        _ => KeyCode::Key1,
    }
}

/// Прямоугольники карточек выбора карт (центр экрана, 5 штук)
fn card_rects() -> Vec<(f32, f32, f32, f32)> {
    let sw = screen_width();
    let sh = screen_height();
    let gap = 22.0;
    let cw = 230.0f32.min((sw - gap * 4.0) / 5.0);
    let ch = 320.0f32;
    let total = cw * 5.0 + gap * 4.0;
    let x0 = (sw - total) * 0.5;
    let y0 = sh * 0.5 - ch * 0.5 + 20.0;
    let mut v = Vec::new();
    for i in 0..5 {
        v.push((x0 + i as f32 * (cw + gap), y0, cw, ch));
    }
    v
}

/// Прямоугольники карточек выбора карты (сетка 3x2)
fn map_pick_rects() -> Vec<(f32, f32, f32, f32)> {
    let sw = screen_width();
    let sh = screen_height();
    let cw = 240.0f32;
    let ch = 170.0f32;
    let gap = 30.0;
    let total_w = cw * 3.0 + gap * 2.0;
    let x0 = (sw - total_w) * 0.5;
    let y0 = sh * 0.5 - ch - gap * 0.5 + 30.0;
    let mut v = Vec::new();
    for i in 0..6 {
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        v.push((x0 + col * (cw + gap), y0 + row * (ch + gap), cw, ch));
    }
    v
}

// ============================ Мультиплеер: запуск ============================

impl Game {
    fn start_host(&mut self) {
        match Net::host() {
            Ok(mut net) => {
                // параметры матча уходят новым игрокам в WELCOME (0 = ∞)
                net.host_rounds = if self.rounds_to_win == u32::MAX { 0 } else { self.rounds_to_win as u8 };
                net.host_palette = self.palette_idx as u8;
                self.role = Role::Host;
                self.net = Some(net);
                self.local_idx = 0;
                self.lan_ip = local_ip();
                self.pvp_started = false;
                self.phase = Phase::HostWait;
                self.msg.clear();
            }
            Err(e) => {
                self.msg = format!("Не удалось создать игру: {}", e);
                self.phase = Phase::Menu;
            }
        }
    }

    fn start_client(&mut self, direct: Option<String>) {
        match Net::client(direct) {
            Ok(net) => {
                self.role = Role::Client;
                self.net = Some(net);
                self.local_idx = 1;
                self.phase = Phase::ClientSearch;
                self.client_pick = -1;
                self.msg.clear();
            }
            Err(e) => {
                self.msg = format!("Не удалось подключиться: {}", e);
                self.phase = Phase::Menu;
            }
        }
    }

    fn start_pvp_match(&mut self) {
        // слот 0 — хост; остальные добавляются по мере подключения
        self.players = vec![Player::new(Vec3::ZERO, 0.0)];
        self.round = 0;
        self.loser = 0;
        self.map_pick_armed = false;
        self.was_blocking = [false; MAX_PLAYERS];
        self.bullets.clear();
        self.trails.clear();
        self.enemies.clear();
        self.entities.clear();
        self.effects.clear();
        self.map_idx = 0;
        self.platforms = self.maps[0].platforms.clone();
        self.loser_offers = Vec::new();
        self.loser_pick = -1;
        // первую карту выбирает хост
        self.phase = Phase::PvpMapPick;
    }

    /// Игрок подключился посреди матча — занимает слот,
    /// включается в бой со следующего раунда
    fn join_player(&mut self, slot: u8) {
        let s = slot as usize;
        while self.players.len() <= s {
            let idx = self.players.len();
            // новый игрок — наблюдатель над центром арены (не под землёй!)
            let mut p = Player::new(self.spectator_pos(), 0.0);
            if idx == s {
                // только что подключившийся: живой, но пока вне раунда
                p.alive = false;
            } else {
                // незанятый слот между ними (теоретически невозможен)
                p.inactive = true;
                p.alive = false;
            }
            self.players.push(p);
        }
    }

    /// Точка над центром арены — для наблюдателей до старта раунда
    fn spectator_pos(&self) -> Vec3 {
        if let Some(m) = self.maps.get(self.map_idx) {
            if let Some(ground) = m.platforms.first() {
                return Vec3::new(ground.pos.x, ground.pos.y + 9.0, ground.pos.z);
            }
        }
        Vec3::new(0.0, 12.0, 0.0)
    }

    /// Игрок отключился: слот сохраняется, в раунде он не участвует
    fn player_disconnected(&mut self, slot: u8) {
        let s = slot as usize;
        if s >= self.players.len() {
            return;
        }
        self.players[s].inactive = true;
        self.players[s].alive = false;
        if self.phase == Phase::PvpFight && self.active_alive_count() <= 1 {
            self.finish_ffa_round(slot);
            return;
        }
        // если отключился проигравший (выбирает карту/арену) —
        // хост выбирает автоматически, чтобы матч не завис
        if self.loser as usize == s {
            match self.phase {
                Phase::PvpMapPick => self.pvp_start_cards(0),
                Phase::PvpCards if !self.loser_offers.is_empty() => self.apply_loser_pick(0),
                _ => {}
            }
        }
    }

    /// Сколько игроков активно и живы в текущем раунде
    fn active_alive_count(&self) -> usize {
        self.players.iter().filter(|p| p.alive && !p.inactive).count()
    }

    /// Раунд завершён: `loser` — последний выбывший, выживший получает очко
    fn finish_ffa_round(&mut self, loser: u8) {
        self.loser = loser;
        for i in 0..self.players.len() {
            if i as u8 != loser && self.players[i].alive && !self.players[i].inactive {
                self.players[i].score += 1;
                break;
            }
        }
        self.round_end_timer = 2.5;
        self.phase = Phase::PvpRoundEnd;
        self.sfx.play(SfxKind::RoundEnd);
    }

    fn pvp_start_cards(&mut self, map_idx: usize) {
        self.map_idx = map_idx.min(self.maps.len() - 1);
        self.platforms = self.maps[self.map_idx].platforms.clone();
        self.round += 1;
        let total = self.players.len();
        for i in 0..total {
            // слот без подключения — вне раунда
            let connected = i == 0
                || self
                    .net
                    .as_ref()
                    .map_or(false, |n| n.has_client(i as u8));
            if !connected {
                self.players[i].inactive = true;
                self.players[i].alive = false;
                continue;
            }
            let p = &mut self.players[i];
            let (sp, yaw) = self.maps[self.map_idx].spawn_for(i, total);
            p.inactive = false;
            p.pos = sp;
            p.yaw = yaw;
            p.pitch = 0.0;
            p.vel = Vec3::ZERO;
            p.hp = p.max_hp;
            p.alive = true;
            p.grounded = false;
            p.temp_hp = 0.0;
            p.temp_hp_timer = 0.0;
            p.shield_hp = 0.0;
            p.dot_amount = 0.0;
            p.dot_timer = 0.0;
            p.poison_timer = 0.0;
            p.poison_dps_in = 0.0;
            p.slow_timer = 0.0;
            p.slow_pct_in = 0.0;
            p.stun_timer = 0.0;
            p.silence_timer = 0.0;
            p.blocking = false;
            p.fire_timer = 0.0;
            p.idle_timer = 0.0;
        }
        self.bullets.clear();
        self.trails.clear();
        self.entities.clear();
        self.effects.clear();
        // 5 карт на выбор — только проигравшему
        self.loser_offers = roll_offers(&self.cards, 5);
        self.loser_pick = -1;
        self.phase = Phase::PvpCards;
    }

    fn pvp_begin_fight(&mut self) {
        self.was_blocking = [false; MAX_PLAYERS];
        self.phase = Phase::PvpFight;
    }

    // ============================ PvP: хост ============================

    fn update_pvp_map_pick_host(&mut self) {
        // ESC хоста — завершить матч (актуально для режима ∞)
        if is_key_pressed(KeyCode::Escape) {
            self.phase = Phase::PvpMatchOver;
            self.sfx.play(SfxKind::RoundEnd);
            return;
        }
        // карту выбирает проигравший (клиент; значения пика 0..maps.len()-1)
        if self.loser != 0 {
            if let Some(net) = self.net.as_ref() {
                if let Some(ni) = net.client_input(self.loser) {
                    if ni.pick >= 0 && (ni.pick as usize) < self.maps.len() && !self.map_pick_armed
                    {
                        self.map_pick_armed = true;
                        self.pvp_start_cards(ni.pick as usize);
                        return;
                    }
                }
            }
        }
        // локальный выбор хоста (первая карта или когда он проигравший)
        if self.loser == 0 {
            for k in 1..=self.maps.len() {
                if is_key_pressed(key_code(k)) {
                    self.pvp_start_cards(k - 1);
                    return;
                }
            }
        }
    }

    fn update_pvp_cards_host(&mut self) {
        // улучшение выбирает ТОЛЬКО проигравший
        if self.loser == 0 {
            // хост — проигравший: клавиши 1–5 или клик
            for k in 1..=5 {
                if is_key_pressed(key_code(k)) {
                    self.apply_loser_pick(k - 1);
                    return;
                }
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                let (mx, my) = mouse_position();
                let rects = card_rects();
                for (i, r) in rects.iter().enumerate() {
                    if i < self.loser_offers.len()
                        && mx >= r.0
                        && mx <= r.0 + r.2
                        && my >= r.1
                        && my <= r.1 + r.3
                    {
                        self.apply_loser_pick(i);
                        return;
                    }
                }
            }
        } else if let Some(net) = self.net.as_ref() {
            // клиент — проигравший: пик с offset +100 (чтобы не спутать
            // со старым выбором карты арены, пришедшим с задержкой)
            if let Some(ni) = net.client_input(self.loser) {
                let pick = ni.pick;
                if pick >= 100 && ((pick - 100) as usize) < self.loser_offers.len() {
                    self.apply_loser_pick((pick - 100) as usize);
                }
            }
        }
    }

    /// Проигравший выбрал карту — применяем и начинаем бой
    fn apply_loser_pick(&mut self, i: usize) {
        if self.loser_pick >= 0 || i >= self.loser_offers.len() {
            return;
        }
        let ci = self.loser_offers[i];
        let li = self.loser as usize;
        if li < self.players.len() {
            (self.cards[ci].apply)(&mut self.players[li]);
            self.players[li].owned.push(self.cards[ci].title);
        }
        self.sfx.play(SfxKind::Card);
        self.loser_pick = i as i8;
        self.pvp_begin_fight();
    }

    fn update_pvp_fight_host(&mut self, dt: f32) {
        let n = self.players.len().max(1);
        let mut inputs = vec![Input::default(); n];
        inputs[0] = self.read_local_input();
        // ввод всех клиентов (копия, чтобы отпустить заимствование net)
        let net_inputs: Vec<(u8, NetInput)> = if let Some(net) = self.net.as_ref() {
            (0..MAX_PLAYERS as u8)
                .filter_map(|s| net.client_input(s).map(|ni| (s, *ni)))
                .collect()
        } else {
            Vec::new()
        };
        for (slot, ni) in net_inputs {
            let s = slot as usize;
            if s < inputs.len() && !self.players[s].inactive {
                let mut inp = Input::from_bits(ni.keys);
                inp.yaw = ni.yaw;
                inp.pitch = ni.pitch;
                inputs[s] = inp;
            }
        }
        self.sim_step(dt, &inputs);
    }

    fn sim_step(&mut self, dt: f32, inputs: &[Input]) {
        for i in 0..self.players.len() {
            // отключившиеся и выбывшие в этом раунде не симулируются
            if self.players[i].inactive || !self.players[i].alive {
                continue;
            }
            let inp = inputs.get(i).copied().unwrap_or_default();
            self.step_player(i, &inp, dt, false);
            if self.phase != Phase::PvpFight {
                return;
            }
        }
        if self.phase != Phase::PvpFight {
            return;
        }
        self.update_bullets(dt);
        self.update_entities(dt);
        for i in 0..self.players.len() {
            if !self.players[i].inactive && self.players[i].alive {
                self.update_player_status(i, dt);
            }
        }
        self.update_auras(dt);
        self.update_effects(dt);
    }

    fn update_pvp_round_end(&mut self, dt: f32) {
        self.round_end_timer -= dt;
        if self.round_end_timer <= 0.0 {
            if self.players.iter().any(|p| p.score >= self.rounds_to_win) {
                self.phase = Phase::PvpMatchOver;
                self.sfx.play(SfxKind::RoundEnd);
            } else {
                // следующую карту и улучшение выбирает проигравший
                self.map_pick_armed = false;
                self.phase = Phase::PvpMapPick;
            }
        }
    }

    fn update_pvp_match_over(&mut self) {
        if is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::Escape) {
            self.close_net();
            self.net = None;
            self.role = Role::Single;
            self.local_idx = 0;
            self.players.clear();
            self.phase = Phase::Menu;
        }
    }

    // ============================ PvP: клиент ============================

    fn update_pvp_fight_client(&mut self, dt: f32) {
        // клиент ещё не в снапшоте хоста — нечего симулировать
        if self.local_idx >= self.players.len() {
            return;
        }
        // мёртвый/наблюдатель не предсказывается: данные придут в снапшоте
        if !self.players[self.local_idx].alive {
            return;
        }
        // клиент предсказывает своё движение локально (плавно, без ожидания хоста);
        // пули, урон и block-карты — авторитетно у хоста
        let input = self.read_local_input();
        self.step_player(self.local_idx, &input, dt, true);
    }

    fn update_client_picks(&mut self) {
        let i_am_loser = self.loser == self.local_idx as u8;
        match self.phase {
            Phase::PvpMapPick => {
                if i_am_loser {
                    for k in 1..=self.maps.len() {
                        if is_key_pressed(key_code(k)) {
                            self.client_pick = (k - 1) as i8;
                        }
                    }
                }
            }
            Phase::PvpCards => {
                // улучшение выбирает только проигравший; offset +100 отличает
                // выбор карт от выбора арены
                if i_am_loser {
                    for k in 1..=5 {
                        if is_key_pressed(key_code(k)) {
                            self.client_pick = 100 + (k - 1) as i8;
                        }
                    }
                    if is_mouse_button_pressed(MouseButton::Left) {
                        let (mx, my) = mouse_position();
                        let rects = card_rects();
                        for (i, r) in rects.iter().enumerate() {
                            if i < self.loser_offers.len()
                                && mx >= r.0
                                && mx <= r.0 + r.2
                                && my >= r.1
                                && my <= r.1 + r.3
                            {
                                self.client_pick = 100 + i as i8;
                            }
                        }
                    }
                }
            }
            _ => {
                self.client_pick = -1;
            }
        }
    }
}

// ============================ Симуляция ============================

impl Game {
    fn nearest_enemy(&self, pos: Vec3) -> Option<Vec3> {
        let mut best: Option<(f32, Vec3)> = None;
        for e in self.enemies.iter() {
            let d = (e.pos - pos).length_squared();
            if best.map_or(true, |(bd, _)| d < bd) {
                best = Some((d, e.pos));
            }
        }
        best.map(|(_, p)| p)
    }

    /// Ближайший живой активный другой игрок (для N-игрокового FFA)
    fn nearest_other_player(&self, idx: usize) -> Option<usize> {
        if idx >= self.players.len() {
            return None;
        }
        let mut best: Option<(f32, usize)> = None;
        for (i, p) in self.players.iter().enumerate() {
            if i == idx || !p.alive || p.inactive {
                continue;
            }
            let d = (p.pos - self.players[idx].pos).length_squared();
            if best.map_or(true, |(bd, _)| d < bd) {
                best = Some((d, i));
            }
        }
        best.map(|(_, i)| i)
    }

    fn nearest_target_for_bullet(&self, b: &Bullet) -> Option<Vec3> {
        if b.from_player == 255 {
            return None;
        }
        if self.role == Role::Single {
            self.nearest_enemy(b.pos)
        } else {
            self.nearest_other_player(b.from_player as usize)
                .map(|o| self.players[o].pos)
        }
    }

    fn step_player(&mut self, idx: usize, input: &Input, dt: f32, predict: bool) {
        if idx >= self.players.len() || !self.players[idx].alive {
            return;
        }
        // взгляд
        self.players[idx].yaw = input.yaw;
        self.players[idx].pitch = input.pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT);
        let stunned = self.players[idx].stun_timer > 0.0;

        // блок (ПКМ)
        let want_block = input.block && !stunned;
        let block_started = want_block && !self.was_blocking[idx];
        self.was_blocking[idx] = want_block;
        self.players[idx].blocking = want_block;
        if block_started && !predict {
            self.trigger_block_cards(idx);
            self.sfx.play(SfxKind::Block);
        }

        // направление желания
        let yaw = self.players[idx].yaw;
        let fwd = Vec3::new(yaw.sin(), 0.0, -yaw.cos());
        let right = Vec3::new(yaw.cos(), 0.0, yaw.sin());
        let mut wish = Vec3::ZERO;
        if !stunned {
            if input.fwd {
                wish += fwd;
            }
            if input.back {
                wish -= fwd;
            }
            if input.right {
                wish += right;
            }
            if input.left {
                wish -= right;
            }
        }
        if wish.length_squared() > 0.0001 {
            wish = wish.normalize();
        }

        let toward = if self.role != Role::Single && self.players.len() > 1 {
            self.nearest_other_player(idx).map(|o| self.players[o].pos)
        } else {
            None
        };
        let speed = self.players[idx].move_speed(WALK_SPEED, input.run && !stunned, toward, self.players[idx].pos);

        // скорость
        let accel = if self.players[idx].grounded { 14.0 } else { 6.0 };
        let k = (accel * dt).min(1.0);
        self.players[idx].vel.x += (wish.x * speed - self.players[idx].vel.x) * k;
        self.players[idx].vel.z += (wish.z * speed - self.players[idx].vel.z) * k;
        self.players[idx].vel.y -= GRAVITY * dt;

        if input.jump && self.players[idx].grounded && !stunned {
            self.players[idx].vel.y = JUMP_VEL * self.players[idx].jump_mult;
            self.players[idx].grounded = false;
            self.sfx.play(SfxKind::Jump);
        }

        // движение по осям X -> Z -> Y
        let mut pos = self.players[idx].pos;
        let mut vel = self.players[idx].vel;
        move_axis(&mut pos, &vel, 0, dt, &self.platforms);
        move_axis(&mut pos, &vel, 2, dt, &self.platforms);
        let vy_before = vel.y;
        if move_axis(&mut pos, &vel, 1, dt, &self.platforms) {
            if vy_before < 0.0 {
                self.players[idx].grounded = true;
            }
            vel.y = 0.0;
        } else {
            self.players[idx].grounded = probe_ground(pos, &self.platforms);
        }
        self.players[idx].pos = pos;
        self.players[idx].vel = vel;

        // стрельба (только авторитетно; клиент не спавнит пули локально)
        self.players[idx].fire_timer -= dt;
        self.players[idx].idle_timer += dt;
        if input.shoot {
            self.players[idx].idle_timer = 0.0;
        }
        if !predict
            && input.shoot
            && !stunned
            && !want_block
            && self.players[idx].silence_timer <= 0.0
            && self.players[idx].fire_timer <= 0.0
        {
            self.fire(idx);
            self.players[idx].fire_timer = self.players[idx].fire_cd();
            let cost = self.players[idx].hp_cost_per_shot;
            if cost > 0.0 {
                self.players[idx].hp -= cost;
                if self.players[idx].hp <= 0.0 {
                    self.on_death(idx);
                    return;
                }
            }
        }

        // падение за карту (смертью управляет хост)
        if !predict && self.players[idx].pos.y < FALL_DEATH_Y {
            self.on_death(idx);
        }
    }

    fn fire(&mut self, idx: usize) {
        let n = 1 + self.players[idx].shots_add.max(0) as usize;
        let empowered = self.players[idx].empowered_idle > 0.0
            && self.players[idx].idle_timer >= self.players[idx].empowered_idle;
        let base_dir = self.players[idx].look_dir();
        let eye = self.players[idx].eye();
        let spread = self.players[idx].spread_add;
        let speed = BULLET_SPEED * self.players[idx].bullet_speed_mult;
        let dmg_base = 12.0 * self.players[idx].dmg_mult * (if empowered { 2.0 } else { 1.0 });
        let (rico, explosive, homing, bdm, bsk, pierce_plat, dddg, rad_mult) = {
            let p = &self.players[idx];
            (
                p.ricochet,
                p.explosive_radius > 0.0,
                p.homing,
                p.bounce_dmg_mult,
                p.bounce_speed_keep,
                p.pierce_platforms,
                p.dist_dmg_growth,
                p.bullet_radius_mult,
            )
        };
        for i in 0..n {
            let mut dir = base_dir;
            let sp = spread + if n > 1 { 0.02 } else { 0.0 };
            if sp > 0.0 {
                let jitter = Vec3::new(
                    rand::gen_range(-1.0, 1.0),
                    rand::gen_range(-1.0, 1.0),
                    rand::gen_range(-1.0, 1.0),
                ) * sp;
                dir = (dir + jitter).normalize_or_zero();
            }
            if n > 1 {
                let off = (i as f32 - (n - 1) as f32 / 2.0) * 0.012;
                let right = Vec3::new(-dir.z, 0.0, dir.x);
                dir = (dir + right * off).normalize_or_zero();
            }
            let id = self.next_id();
            self.bullets.push(Bullet {
                id,
                pos: eye + dir * 0.55,
                vel: dir * speed,
                radius: BULLET_RADIUS * rad_mult,
                damage: dmg_base,
                life: BULLET_LIFE,
                from_player: idx as u8,
                dead: false,
                ricochet_left: rico,
                pierce_left: 0,
                explosive,
                homing,
                bounce_dmg_mult: bdm,
                bounce_speed_keep: bsk,
                pierce_platforms: pierce_plat,
                dist_traveled: 0.0,
                dist_dmg_growth: dddg,
                owner_idx: idx as u8,
            });
        }
        if empowered {
            self.players[idx].idle_timer = 0.0;
        }
        self.sfx.play(SfxKind::Shot);
        self.effects.push(Effect {
            pos: eye + base_dir * 0.9,
            t: 0.0,
            dur: 0.07,
            max_radius: 0.18,
            color: GOLD,
        });
    }

    fn fire_aimed(&mut self, idx: usize, dir: Vec3) {
        let eye = self.players[idx].eye();
        let speed = BULLET_SPEED * self.players[idx].bullet_speed_mult;
        let dmg = 12.0 * self.players[idx].dmg_mult;
        let id = self.next_id();
        self.bullets.push(Bullet {
            id,
            pos: eye + dir * 0.55,
            vel: dir * speed,
            radius: BULLET_RADIUS * self.players[idx].bullet_radius_mult,
            damage: dmg,
            life: BULLET_LIFE,
            from_player: idx as u8,
            dead: false,
            ricochet_left: self.players[idx].ricochet,
            pierce_left: 0,
            explosive: self.players[idx].explosive_radius > 0.0,
            homing: self.players[idx].homing,
            bounce_dmg_mult: 1.0,
            bounce_speed_keep: 1.0,
            pierce_platforms: self.players[idx].pierce_platforms,
            dist_traveled: 0.0,
            dist_dmg_growth: 0.0,
            owner_idx: idx as u8,
        });
    }

    // ============================ Пули ============================

    fn update_bullets(&mut self, dt: f32) {
        const SUBSTEPS: usize = 3;
        let sdt = dt / SUBSTEPS as f32;
        let mut i = 0;
        while i < self.bullets.len() {
            let mut exploded: Option<Vec3> = None;

            for _ in 0..SUBSTEPS {
                if self.bullets[i].dead {
                    break;
                }
                let mut nx = self.bullets[i].pos;
                let mut nv = self.bullets[i].vel;
                let mut ndmg = self.bullets[i].damage;
                let mut ndist = self.bullets[i].dist_traveled;
                let life_left = self.bullets[i].life - sdt;
                let brad = self.bullets[i].radius;

                // самонаведение
                if self.bullets[i].homing > 0.0 {
                    if let Some(tp) = self.nearest_target_for_bullet(&self.bullets[i]) {
                        let cur = nv.length();
                        let mut dir = nv.normalize_or_zero();
                        let want = (tp - nx).normalize_or_zero();
                        dir = dir
                            .lerp(want, (self.bullets[i].homing * 5.0 * sdt).min(1.0))
                            .normalize_or_zero();
                        nv = dir * cur;
                    }
                }

                let step = nv * sdt;
                nx += step;
                ndist += step.length();

                // платформы
                if !self.bullets[i].pierce_platforms {
                    let mut plat_hit = false;
                    for plat in self.platforms.iter() {
                        let half = plat.half();
                        if sphere_hits_aabb(nx, brad, plat.pos, half) {
                            let d = Vec3::new(
                                (nx.x - plat.pos.x) / (half.x + brad),
                                (nx.y - plat.pos.y) / (half.y + brad),
                                (nx.z - plat.pos.z) / (half.z + brad),
                            );
                            let mut n = Vec3::ZERO;
                            let (ax, ay, az) = (d.x.abs(), d.y.abs(), d.z.abs());
                            if ax >= ay && ax >= az {
                                n.x = d.x.signum();
                            } else if ay >= az {
                                n.y = d.y.signum();
                            } else {
                                n.z = d.z.signum();
                            }
                            let rico = self.bullets[i].ricochet_left;
                            if rico > 0 {
                                let dot = nv.dot(n);
                                nv = (nv - n * (2.0 * dot)) * self.bullets[i].bounce_speed_keep;
                                ndmg *= self.bullets[i].bounce_dmg_mult;
                                nx += n * 0.06;
                                self.bullets[i].ricochet_left = rico - 1;
                            } else {
                                plat_hit = true;
                            }
                            break;
                        }
                    }
                    if plat_hit {
                        self.bullets[i].dead = true;
                        if self.bullets[i].explosive {
                            exploded = Some(nx);
                        } else {
                            self.effects.push(Effect {
                                pos: nx,
                                t: 0.0,
                                dur: 0.12,
                                max_radius: 0.25,
                                color: LIGHTGRAY,
                            });
                        }
                        break;
                    }
                }

                // враги (SP)
                if ndist > 0.5 {
                    let mut enemy_hit: Option<usize> = None;
                    for (ei, e) in self.enemies.iter().enumerate() {
                        let rr = brad + ENEMY_RADIUS;
                        if (nx - e.pos).length_squared() <= rr * rr {
                            enemy_hit = Some(ei);
                            break;
                        }
                    }
                    if let Some(ei) = enemy_hit {
                        self.bullets[i].dead = true;
                        if self.bullets[i].explosive {
                            exploded = Some(nx);
                        }
                        let owner = self.bullets[i].owner_idx as usize;
                        let dmg = ndmg * (1.0 + self.bullets[i].dist_dmg_growth * ndist);
                        self.hit_enemy(ei, dmg, owner, nx);
                        break;
                    }
                }

                // игроки / вражеские пули
                if ndist > 0.8 {
                    let mut player_hit: Option<usize> = None;
                    for pi in 0..self.players.len() {
                        if pi as u8 == self.bullets[i].from_player || !self.players[pi].alive {
                            continue;
                        }
                        if sphere_hits_aabb(nx, brad, self.players[pi].pos, PLAYER_HALF) {
                            player_hit = Some(pi);
                            break;
                        }
                    }
                    if let Some(pi) = player_hit {
                        self.bullets[i].dead = true;
                        if self.bullets[i].explosive {
                            exploded = Some(nx);
                        }
                        let owner = self.bullets[i].owner_idx;
                        let dmg = ndmg * (1.0 + self.bullets[i].dist_dmg_growth * ndist);
                        self.hit_player_bullet(pi, dmg, owner, nx);
                        break;
                    }
                }

                // запись шага
                self.bullets[i].pos = nx;
                self.bullets[i].vel = nv;
                self.bullets[i].damage = ndmg;
                self.bullets[i].dist_traveled = ndist;
                self.bullets[i].life = life_left;
                if life_left <= 0.0 {
                    self.bullets[i].dead = true;
                    break;
                }
            }
            if let Some(pos) = exploded {
                let owner = self.bullets[i].owner_idx;
                self.explode(pos, owner);
            }
            i += 1;
        }
        self.bullets.retain(|b| !b.dead);
        self.update_trails(dt);
    }

    fn explode(&mut self, pos: Vec3, owner: u8) {
        self.sfx.play(SfxKind::Explode);
        let (radius, dmg) = if (owner as usize) < self.players.len() {
            let p = &self.players[owner as usize];
            (p.explosive_radius.max(1.5), p.splash_dmg.max(5.0))
        } else {
            (2.5, 12.0)
        };
        self.effects.push(Effect {
            pos,
            t: 0.0,
            dur: 0.35,
            max_radius: radius,
            color: ORANGE,
        });
        self.area_damage(pos, radius, dmg, owner);
    }

    fn area_damage(&mut self, center: Vec3, radius: f32, dmg: f32, owner: u8) {
        // игроки
        let mut hits: Vec<usize> = Vec::new();
        for i in 0..self.players.len() {
            if i as u8 == owner {
                continue;
            }
            if self.players[i].alive && (self.players[i].pos - center).length() <= radius + 0.6 {
                hits.push(i);
            }
        }
        for i in hits {
            let attacker = if owner < 255 { Some(owner as usize) } else { None };
            self.apply_damage(i, dmg, attacker);
        }
        // враги (в обратном порядке: on_enemy_death удаляет элемент)
        let mut ehits: Vec<usize> = Vec::new();
        for (i, e) in self.enemies.iter().enumerate() {
            if (e.pos - center).length() <= radius + ENEMY_RADIUS {
                ehits.push(i);
            }
        }
        for &i in ehits.iter().rev() {
            self.enemies[i].hp -= dmg;
            self.enemies[i].hit_flash = 0.12;
            if self.enemies[i].hp <= 0.0 {
                self.on_enemy_death(i, owner as usize);
            }
        }
    }
}

impl Game {
    // ============================ Враги (SP) ============================

    fn update_enemies(&mut self, dt: f32) {
        for i in 0..self.enemies.len() {
            if self.enemies[i].stun_timer > 0.0 {
                self.enemies[i].stun_timer -= dt;
                continue;
            }
            if self.enemies[i].slow_timer > 0.0 {
                self.enemies[i].slow_timer -= dt;
            }
            if self.enemies[i].silence_timer > 0.0 {
                self.enemies[i].silence_timer -= dt;
            }
            if self.enemies[i].hit_flash > 0.0 {
                self.enemies[i].hit_flash -= dt;
            }
            let slow_mult = if self.enemies[i].slow_timer > 0.0 { 0.4 } else { 1.0 };
            self.enemies[i].t += dt * self.enemies[i].speed * slow_mult;
            let off = (self.enemies[i].t + self.enemies[i].phase).sin() * self.enemies[i].amp;
            self.enemies[i].pos = self.enemies[i].base + self.enemies[i].axis * off;

            // яд
            if self.enemies[i].poison_timer > 0.0 {
                self.enemies[i].poison_timer -= dt;
                self.enemies[i].hp -= self.enemies[i].poison_dps * dt;
            }

            // стрельба по игроку
            self.enemies[i].fire_timer -= dt;
            if self.enemies[i].fire_timer <= 0.0
                && self.enemies[i].silence_timer <= 0.0
                && self.players.get(0).map_or(false, |p| p.alive)
            {
                let to_p = self.players[0].eye() - self.enemies[i].pos;
                let dist = to_p.length();
                if dist < ENEMY_RANGE && dist > 0.5 {
                    self.enemies[i].fire_timer = self.enemies[i].fire_cd;
                    self.sfx.play(SfxKind::Shot);
                    let dir = to_p / dist;
                    let id = self.next_id();
                    self.bullets.push(Bullet {
                        id,
                        pos: self.enemies[i].pos + dir * 0.7,
                        vel: dir * ENEMY_BULLET_SPEED,
                        radius: ENEMY_BULLET_RADIUS,
                        damage: 8.0,
                        life: ENEMY_BULLET_LIFE,
                        from_player: 255,
                        dead: false,
                        ricochet_left: 0,
                        pierce_left: 0,
                        explosive: false,
                        homing: 0.0,
                        bounce_dmg_mult: 1.0,
                        bounce_speed_keep: 1.0,
                        pierce_platforms: false,
                        dist_traveled: 0.0,
                        dist_dmg_growth: 0.0,
                        owner_idx: 255,
                    });
                } else {
                    self.enemies[i].fire_timer = 0.4;
                }
            }
        }
        // смерть от урона/яда (в обратном порядке)
        let mut i = self.enemies.len();
        while i > 0 {
            i -= 1;
            if self.enemies[i].hp <= 0.0 {
                self.on_enemy_death(i, 0);
            }
        }
    }

    fn on_enemy_death(&mut self, ei: usize, owner: usize) {
        if ei >= self.enemies.len() {
            return;
        }
        let pos = self.enemies[ei].pos;
        self.enemies.remove(ei);
        self.kills += 1;
        self.effects.push(Effect {
            pos,
            t: 0.0,
            dur: 0.25,
            max_radius: 1.0,
            color: RED,
        });
        if owner < self.players.len() {
            let shock = {
                let p = &mut self.players[owner];
                if p.lifesteal_flat > 0.0 {
                    p.hp = (p.hp + p.lifesteal_flat).min(p.max_hp);
                }
                if p.shield_on_kill > 0.0 {
                    p.shield_hp += p.shield_on_kill;
                }
                p.shockwave_on_kill
            };
            if shock > 0.0 {
                self.entities.push(Entity {
                    kind: EntityKind::Shockwave,
                    pos,
                    vel: Vec3::ZERO,
                    t: 0.0,
                    dur: 0.4,
                    radius: shock,
                    dmg: 0.0,
                    owner: owner as u8,
                    tick_timer: 0.0,
                });
                self.area_damage(pos, shock, 15.0, owner as u8);
            }
        }
    }

    fn hit_enemy(&mut self, ei: usize, dmg: f32, owner: usize, pos: Vec3) {
        if ei >= self.enemies.len() {
            return;
        }
        self.enemies[ei].hp -= dmg;
        self.enemies[ei].hit_flash = 0.12;
        if owner < self.players.len() {
            let (pd, pdur, sdur, stund, knock, toxic, cd_reset, leech, thp, thp_dur, speed_hit) = {
                let p = &self.players[owner];
                (
                    p.poison_dps,
                    p.poison_dur,
                    p.slow_dur,
                    p.stun_dur,
                    p.knockback,
                    p.toxic_cloud,
                    p.cd_reset_on_hit,
                    p.leech_pct,
                    p.temp_hp_on_hit,
                    p.temp_hp_dur,
                    p.speed_on_hit,
                )
            };
            if pd > 0.0 {
                self.enemies[ei].poison_timer = pdur;
                self.enemies[ei].poison_dps = pd;
            }
            if sdur > 0.0 {
                self.enemies[ei].slow_timer = sdur;
            }
            if stund > 0.0 {
                self.enemies[ei].stun_timer = stund;
            }
            if knock > 0.0 {
                let dir = (self.enemies[ei].pos - pos).normalize_or_zero();
                self.enemies[ei].pos += dir * knock * 0.15;
            }
            if toxic {
                self.entities.push(Entity {
                    kind: EntityKind::Cloud,
                    pos,
                    vel: Vec3::ZERO,
                    t: 0.0,
                    dur: 3.0,
                    radius: 2.5,
                    dmg: 4.0,
                    owner: owner as u8,
                    tick_timer: 0.0,
                });
            }
            {
                let p = &mut self.players[owner];
                if cd_reset {
                    p.fire_timer = 0.0;
                }
                if leech > 0.0 {
                    p.hp = (p.hp + dmg * leech).min(p.max_hp);
                }
                if thp > 0.0 {
                    p.temp_hp = thp;
                    p.temp_hp_timer = thp_dur;
                }
                if speed_hit && p.speed_after_hit_mult > 1.0 {
                    p.speed_after_hit_timer = 3.0;
                }
            }
        }
        if self.enemies[ei].hp <= 0.0 {
            self.on_enemy_death(ei, owner);
        }
    }

    fn hit_player_bullet(&mut self, pi: usize, dmg: f32, owner: u8, pos: Vec3) {
        if pi >= self.players.len() || !self.players[pi].alive {
            return;
        }
        if owner < 255 && (owner as usize) != pi && (owner as usize) < self.players.len() {
            let (pd, pdur, slow_pct, sdur, stund, knock, toxic, cd_reset, leech, thp, thp_dur, speed_hit) = {
                let p = &self.players[owner as usize];
                (
                    p.poison_dps,
                    p.poison_dur,
                    p.slow_pct,
                    p.slow_dur,
                    p.stun_dur,
                    p.knockback,
                    p.toxic_cloud,
                    p.cd_reset_on_hit,
                    p.leech_pct,
                    p.temp_hp_on_hit,
                    p.temp_hp_dur,
                    p.speed_on_hit,
                )
            };
            if pd > 0.0 {
                self.players[pi].poison_timer = pdur;
                self.players[pi].poison_dps_in = pd;
            }
            if sdur > 0.0 {
                self.players[pi].slow_timer = sdur;
                self.players[pi].slow_pct_in = slow_pct.max(0.3);
            }
            if stund > 0.0 {
                self.players[pi].stun_timer = stund;
            }
            if knock > 0.0 {
                let dir = (self.players[pi].pos - pos).normalize_or_zero();
                self.players[pi].vel += dir * knock;
                self.players[pi].vel.y += knock * 0.3;
            }
            if toxic {
                self.entities.push(Entity {
                    kind: EntityKind::Cloud,
                    pos,
                    vel: Vec3::ZERO,
                    t: 0.0,
                    dur: 3.0,
                    radius: 2.5,
                    dmg: 4.0,
                    owner,
                    tick_timer: 0.0,
                });
            }
            {
                let p = &mut self.players[owner as usize];
                if cd_reset {
                    p.fire_timer = 0.0;
                }
                if leech > 0.0 {
                    p.hp = (p.hp + dmg * leech).min(p.max_hp);
                }
                if thp > 0.0 {
                    p.temp_hp = thp;
                    p.temp_hp_timer = thp_dur;
                }
                if speed_hit && p.speed_after_hit_mult > 1.0 {
                    p.speed_after_hit_timer = 3.0;
                }
            }
        }
        self.sfx.play(SfxKind::Hit);
        self.apply_damage(pi, dmg, if owner < 255 { Some(owner as usize) } else { None });
    }

    // ============================ Урон и смерти ============================

    fn apply_damage(&mut self, target: usize, mut dmg: f32, attacker: Option<usize>) {
        if target >= self.players.len() {
            return;
        }
        let mut died = false;
        self.sfx.play(SfxKind::Hurt);
        {
            let p = &mut self.players[target];
            if !p.alive {
                return;
            }
            if p.pristine && p.hp + p.temp_hp + p.shield_hp > p.max_hp * 0.9 {
                dmg *= 0.6;
            }
            dmg *= 1.0 - p.armor_pct.min(0.75);
            if p.blocking {
                dmg *= 0.5;
            }
            if dmg <= 0.0 {
                return;
            }
            if p.decay {
                let delayed = dmg * 0.6;
                dmg *= 0.4;
                p.dot_amount += delayed;
                p.dot_timer = 4.0;
            }
            if p.temp_hp > 0.0 {
                let a = p.temp_hp.min(dmg);
                p.temp_hp -= a;
                dmg -= a;
            }
            if p.shield_hp > 0.0 && dmg > 0.0 {
                let a = p.shield_hp.min(dmg);
                p.shield_hp -= a;
                dmg -= a;
            }
            p.hp -= dmg;
            if p.hp <= 0.0 {
                died = true;
            }
        }
        // вампиризм атакующего
        if let Some(ai) = attacker {
            if ai < self.players.len() && ai != target && self.players[ai].leech_pct > 0.0 {
                let heal = dmg * self.players[ai].leech_pct;
                self.players[ai].hp = (self.players[ai].hp + heal).min(self.players[ai].max_hp);
            }
            // шипы
            let thorns = self.players[target].thorns_pct;
            if thorns > 0.0 && ai != target {
                let reflect = dmg * thorns;
                self.players[ai].hp -= reflect;
                if self.players[ai].hp <= 0.0 && self.players[ai].alive {
                    self.on_death(ai);
                }
            }
        }
        if died {
            self.on_death(target);
        }
    }

    fn on_death(&mut self, idx: usize) {
        if idx >= self.players.len() || !self.players[idx].alive {
            return;
        }
        if self.players[idx].phoenix > 0 {
            self.players[idx].phoenix -= 1;
            self.players[idx].hp = self.players[idx].max_hp * 0.5;
            self.players[idx].temp_hp = 0.0;
            self.players[idx].shield_hp = 0.0;
            self.players[idx].dot_amount = 0.0;
            self.players[idx].dot_timer = 0.0;
            let (sp, _) = self.maps[self.map_idx].spawn_for(idx, self.players.len());
            self.players[idx].pos = sp + Vec3::new(0.0, 0.5, 0.0);
            self.players[idx].vel = Vec3::ZERO;
            self.effects.push(Effect {
                pos: self.players[idx].pos,
                t: 0.0,
                dur: 0.5,
                max_radius: 2.0,
                color: ORANGE,
            });
            return;
        }
        self.players[idx].alive = false;
        self.players[idx].hp = 0.0;
        self.players[idx].temp_hp = 0.0;
        self.players[idx].shield_hp = 0.0;
        self.sfx.play(SfxKind::Death);
        self.effects.push(Effect {
            pos: self.players[idx].pos,
            t: 0.0,
            dur: 0.4,
            max_radius: 1.5,
            color: RED,
        });
        if self.phase == Phase::PvpFight {
            // FFA: раунд заканчивается, когда остался один живой активный игрок
            if self.active_alive_count() <= 1 {
                self.finish_ffa_round(idx as u8);
            }
        } else if self.role == Role::Single && self.phase == Phase::SpFight {
            self.phase = Phase::SpGameOver;
        }
    }

    // ============================ Сущности ============================

    fn update_entities(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.entities.len() {
            self.entities[i].t += dt;
            match self.entities[i].kind {
                EntityKind::Cloud => {
                    self.entities[i].tick_timer -= dt;
                    if self.entities[i].tick_timer <= 0.0 {
                        self.entities[i].tick_timer = 0.5;
                        let (pos, radius, dmg, owner) = {
                            let e = &self.entities[i];
                            (e.pos, e.radius, e.dmg, e.owner)
                        };
                        self.area_damage(pos, radius, dmg, owner);
                    }
                }
                EntityKind::Bomb => {
                    self.entities[i].vel.y -= GRAVITY * dt;
                    let v = self.entities[i].vel;
                    self.entities[i].pos += v * dt;
                    let pos = self.entities[i].pos;
                    let mut boom = self.entities[i].t >= self.entities[i].dur;
                    if !boom {
                        for plat in self.platforms.iter() {
                            if sphere_hits_aabb(pos, 0.3, plat.pos, plat.half()) {
                                boom = true;
                                break;
                            }
                        }
                    }
                    if boom {
                        let (dmg, owner, radius) = {
                            let e = &self.entities[i];
                            (e.dmg, e.owner, e.radius)
                        };
                        self.entities[i].t = self.entities[i].dur + 1.0;
                        self.effects.push(Effect {
                            pos,
                            t: 0.0,
                            dur: 0.3,
                            max_radius: radius,
                            color: ORANGE,
                        });
                        self.area_damage(pos, radius, dmg, owner);
                    }
                }
                EntityKind::Saw => {
                    let owner = self.entities[i].owner as usize;
                    if owner < self.players.len() && self.players[owner].alive {
                        let ang = self.entities[i].t * 7.0;
                        let c = self.players[owner].pos;
                        self.entities[i].pos = c + Vec3::new(ang.cos() * 2.2, 0.6, ang.sin() * 2.2);
                        self.entities[i].tick_timer -= dt;
                        if self.entities[i].tick_timer <= 0.0 {
                            self.entities[i].tick_timer = 0.35;
                            let (pos, radius, dmg, own) = {
                                let e = &self.entities[i];
                                (e.pos, e.radius, e.dmg, e.owner)
                            };
                            self.area_damage(pos, radius, dmg, own);
                        }
                    }
                }
                EntityKind::Shockwave | EntityKind::Supernova => {}
            }
            i += 1;
        }
        self.entities.retain(|e| e.t < e.dur);
    }

    fn update_effects(&mut self, dt: f32) {
        for e in self.effects.iter_mut() {
            e.t += dt;
        }
        self.effects.retain(|e| e.t < e.dur);
    }

    // ============================ Статусы и ауры ============================

    fn update_player_status(&mut self, idx: usize, dt: f32) {
        if idx >= self.players.len() || !self.players[idx].alive {
            return;
        }
        if self.players[idx].poison_timer > 0.0 {
            self.players[idx].poison_timer -= dt;
            self.players[idx].hp -= self.players[idx].poison_dps_in * dt;
        }
        if self.players[idx].slow_timer > 0.0 {
            self.players[idx].slow_timer -= dt;
        }
        if self.players[idx].stun_timer > 0.0 {
            self.players[idx].stun_timer -= dt;
        }
        if self.players[idx].silence_timer > 0.0 {
            self.players[idx].silence_timer -= dt;
        }
        if self.players[idx].temp_hp_timer > 0.0 {
            self.players[idx].temp_hp_timer -= dt;
            if self.players[idx].temp_hp_timer <= 0.0 {
                self.players[idx].temp_hp = 0.0;
            }
        }
        if self.players[idx].speed_after_hit_timer > 0.0 {
            self.players[idx].speed_after_hit_timer -= dt;
        }
        if self.players[idx].regen > 0.0 && self.players[idx].hp < self.players[idx].max_hp {
            self.players[idx].hp =
                (self.players[idx].hp + self.players[idx].regen * dt).min(self.players[idx].max_hp);
        }
        // отложенный урон (Распад)
        if self.players[idx].dot_timer > 0.0 {
            self.players[idx].dot_timer -= dt;
            if self.players[idx].dot_amount > 0.0 {
                let rate = self.players[idx].dot_amount / 4.0;
                let tick = (rate * dt).min(self.players[idx].dot_amount);
                self.players[idx].dot_amount -= tick;
                self.players[idx].hp -= tick;
            }
        } else {
            self.players[idx].dot_amount = 0.0;
        }
        if self.players[idx].hp <= 0.0 {
            self.on_death(idx);
        }
    }

    fn update_auras(&mut self, dt: f32) {
        for i in 0..self.players.len() {
            let alive = self.players[i].alive;
            let pos = self.players[i].pos;
            let slow_r = self.players[i].aura_slow_radius;
            let drain_r = self.players[i].drain_radius;
            let drain_pct = self.players[i].drain_pct;
            if !alive {
                continue;
            }
            if slow_r > 0.0 {
                for e in self.enemies.iter_mut() {
                    if (e.pos - pos).length() < slow_r {
                        e.slow_timer = 0.2;
                    }
                }
            }
            if drain_r > 0.0 {
                let mut ehits: Vec<usize> = Vec::new();
                for (ei, e) in self.enemies.iter().enumerate() {
                    if (e.pos - pos).length() < drain_r {
                        ehits.push(ei);
                    }
                }
                for ei in ehits {
                    self.enemies[ei].hp -= 8.0 * dt;
                }
                if self.role != Role::Single && self.players.len() > 1 {
                    if let Some(o) = self.nearest_other_player(i) {
                        if self.players[o].alive
                            && !self.players[o].inactive
                            && (self.players[o].pos - pos).length() < drain_r
                        {
                            self.players[o].hp -= 5.0 * dt * self.players[o].max_hp / 100.0;
                            self.players[i].hp = (self.players[i].hp
                                + drain_pct * 50.0 * dt)
                                .min(self.players[i].max_hp);
                        }
                    }
                }
            }
        }
    }

    // ============================ Блок-карты ============================

    fn trigger_block_cards(&mut self, idx: usize) {
        let (frost, heal, bombs, echo, emp, implode, overpower, radar, charge, shock, silence, statics, saw, supernova, tactical, teleport) = {
            let p = &self.players[idx];
            (
                p.b_frost, p.b_heal, p.b_bombs, p.b_echo, p.b_emp, p.b_implode, p.b_overpower,
                p.b_radar, p.b_charge, p.b_shock, p.b_silence, p.b_static, p.b_saw, p.b_supernova,
                p.b_tactical, p.b_teleport,
            )
        };
        let has_other = self.role != Role::Single && self.players.len() > 1;
        // в FFA блок-эффекты нацелены на ближайшего живого игрока
        let other_idx = if has_other {
            self.nearest_other_player(idx)
        } else {
            None
        };
        let other_ok = other_idx.is_some();
        let other = other_idx.unwrap_or(idx);

        if heal {
            self.players[idx].hp = (self.players[idx].hp + 15.0).min(self.players[idx].max_hp);
        }
        if echo {
            self.players[idx].temp_hp += 10.0;
            self.players[idx].temp_hp_timer = 3.0;
        }
        if tactical {
            self.players[idx].fire_timer = 0.0;
        }
        if charge {
            let dir = self.players[idx].look_dir();
            let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
            self.players[idx].vel += flat * 18.0 + Vec3::new(0.0, 3.0, 0.0);
        }
        if frost {
            if other_ok {
                self.players[other].slow_timer = 2.0;
                self.players[other].slow_pct_in = 0.5;
            }
            for e in self.enemies.iter_mut() {
                if (e.pos - self.players[idx].pos).length() < 8.0 {
                    e.slow_timer = 2.0;
                }
            }
        }
        if emp && other_ok {
            self.players[other].slow_timer = 1.5;
            self.players[other].slow_pct_in = 0.4;
        }
        if statics && other_ok {
            self.players[other].slow_timer = 1.0;
            self.players[other].slow_pct_in = 0.3;
            self.apply_damage(other, 5.0, Some(idx));
        }
        if silence && other_ok {
            self.players[other].silence_timer = 1.5;
        }
        if overpower && other_ok {
            let d = self.players[other].max_hp * 0.15;
            self.apply_damage(other, d, Some(idx));
        }
        if bombs && other_ok {
            let pos = self.players[other].pos + Vec3::new(0.0, 7.0, 0.0);
            self.entities.push(Entity {
                kind: EntityKind::Bomb,
                pos,
                vel: Vec3::ZERO,
                t: 0.0,
                dur: 3.0,
                radius: 3.0,
                dmg: 30.0,
                owner: idx as u8,
                tick_timer: 0.0,
            });
        }
        if implode && other_ok {
            let delta = self.players[idx].pos - self.players[other].pos;
            let dir = delta.normalize_or_zero();
            let d = delta.length().min(4.0);
            self.players[other].pos += dir * d;
        }
        if supernova && other_ok {
            let delta = self.players[idx].pos - self.players[other].pos;
            let dir = delta.normalize_or_zero();
            let d = delta.length().min(3.0);
            self.players[other].pos += dir * d;
            self.players[other].stun_timer = 0.8;
            self.effects.push(Effect {
                pos: self.players[other].pos,
                t: 0.0,
                dur: 0.5,
                max_radius: 3.0,
                color: PURPLE,
            });
        }
        if shock && other_ok {
            let dir = (self.players[other].pos - self.players[idx].pos).normalize_or_zero();
            self.players[other].vel += dir * 14.0 + Vec3::new(0.0, 6.0, 0.0);
        }
        if radar && other_ok {
            let target = self.players[other].pos;
            let dir = (target - self.players[idx].eye()).normalize_or_zero();
            self.fire_aimed(idx, dir);
        }
        if saw {
            self.entities.push(Entity {
                kind: EntityKind::Saw,
                pos: self.players[idx].pos,
                vel: Vec3::ZERO,
                t: 0.0,
                dur: 2.0,
                radius: 1.3,
                dmg: 12.0,
                owner: idx as u8,
                tick_timer: 0.0,
            });
        }
        if teleport {
            let dir = self.players[idx].look_dir();
            let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
            for dist in [5.0f32, 3.0, 1.5] {
                let np = self.players[idx].pos + flat * dist;
                let mut blocked = false;
                for plat in self.platforms.iter() {
                    if sphere_hits_aabb(np, PLAYER_HALF.x, plat.pos, plat.half()) {
                        blocked = true;
                        break;
                    }
                }
                if !blocked {
                    self.players[idx].pos = np;
                    break;
                }
            }
            self.effects.push(Effect {
                pos: self.players[idx].pos,
                t: 0.0,
                dur: 0.3,
                max_radius: 1.0,
                color: VIOLET,
            });
        }
    }
}

// ============================ Снапшоты ============================

impl Game {
    fn build_snapshot(&mut self) -> Vec<u8> {
        let mut b = SnapshotBuilder::new();
        // первый байт — тип пакета: клиентский poll() ищет MSG_SNAPSHOT,
        // а SnapshotReader пропускает этот байт при чтении
        b.u8(MSG_SNAPSHOT);
        b.u8(phase_code(self.phase));
        b.u8(self.map_idx as u8);
        b.u32(self.round);
        b.u8(self.loser);
        b.u8(self.players.len() as u8);
        for i in 0..self.players.len() {
            let p = &self.players[i];
            b.vec3(p.pos);
            b.f32(p.yaw);
            b.f32(p.pitch);
            b.f32(p.hp);
            b.f32(p.max_hp);
            b.f32(p.temp_hp);
            b.f32(p.shield_hp);
            b.u8(p.alive as u8);
            b.u8(p.blocking as u8);
            b.u8((p.stun_timer > 0.0) as u8);
            b.u8((p.poison_timer > 0.0) as u8);
            b.u8((p.silence_timer > 0.0) as u8);
            b.u8((p.slow_timer > 0.0) as u8);
            b.u32(p.score);
        }
        b.u32(self.bullets.len() as u32);
        for bl in self.bullets.iter() {
            b.u32(bl.id);
            b.vec3(bl.pos);
            b.f32(bl.radius);
            b.u8(bl.from_player);
            b.f32(bl.damage);
            b.vec3(bl.vel);
        }
        b.u32(self.entities.len() as u32);
        for e in self.entities.iter() {
            b.u8(match e.kind {
                EntityKind::Cloud => 0,
                EntityKind::Bomb => 1,
                EntityKind::Saw => 2,
                EntityKind::Shockwave => 3,
                EntityKind::Supernova => 4,
            });
            b.vec3(e.pos);
            b.f32(e.radius);
            b.u8(e.owner);
        }
        b.u32(self.effects.len() as u32);
        for f in self.effects.iter() {
            b.vec3(f.pos);
            b.f32(f.max_radius);
            b.f32((f.t / f.dur).clamp(0.0, 1.0));
            b.color(f.color);
        }
        b.u8(self.loser_offers.len() as u8);
        for &i in self.loser_offers.iter() {
            b.u8(i as u8);
        }
        b.i8(self.loser_pick);
        b.u8(if self.rounds_to_win == u32::MAX { 0 } else { self.rounds_to_win as u8 });
        b.u8(self.palette_idx as u8);
        b.finish()
    }

    fn apply_snapshot(&mut self, buf: &[u8]) {
        if buf.len() < 2 {
            return;
        }
        let mut r = SnapshotReader::new(buf);
        let phase = r.u8();
        let map_idx = r.u8() as usize;
        let round = r.u32();
        let loser = r.u8();
        let count = r.u8() as usize;
        let new_phase = phase_from_code(phase);
        // сбрасываем старый выбор при переходе в фазы выбора (карты или арены)
        if (new_phase == Phase::PvpCards || new_phase == Phase::PvpMapPick)
            && self.phase != new_phase
        {
            self.client_pick = -1;
        }
        self.phase = new_phase;
        // карту перезагружаем при смене карты ИЛИ при несовпадении
        // количества платформ (клиент мог стартовать с той же map_idx,
        // но пустой геометрией — иначе арена не загрузится)
        if map_idx < self.maps.len()
            && (self.map_idx != map_idx || self.platforms.len() != self.maps[map_idx].platforms.len())
        {
            self.map_idx = map_idx;
            self.platforms = self.maps[map_idx].platforms.clone();
        }
        self.round = round;
        self.loser = loser;
        while self.players.len() < count {
            self.players.push(Player::new(Vec3::ZERO, 0.0));
        }
        self.players.truncate(count);
        for i in 0..count {
            let pos = r.vec3();
            let yaw = r.f32();
            let pitch = r.f32();
            let hp = r.f32();
            let max_hp = r.f32();
            let temp_hp = r.f32();
            let shield_hp = r.f32();
            let alive = r.u8();
            let blocking = r.u8();
            let stun = r.u8();
            let poison = r.u8();
            let silence = r.u8();
            let slow = r.u8();
            let score = r.u32();
            let p = &mut self.players[i];
            if i == self.local_idx && self.role == Role::Client {
                // свой игрок: взгляд не трогаем (им управляет игрок),
                // позицию мягко подтягиваем к авторитетной
                let delta = pos - p.pos;
                let d2 = delta.length_squared();
                if self.phase == Phase::PvpFight {
                    if d2 > 9.0 {
                        // сильное расхождение (телепорт/респавн) — snapping
                        p.pos = pos;
                        p.vel = Vec3::ZERO;
                    } else if d2 > 0.0025 {
                        p.pos += delta * 0.25;
                    }
                } else {
                    p.pos = pos;
                    p.vel = Vec3::ZERO;
                    p.yaw = yaw;
                    p.pitch = pitch;
                }
            } else {
                p.pos = pos;
                p.yaw = yaw;
                p.pitch = pitch;
            }
            p.hp = hp;
            p.max_hp = max_hp;
            p.temp_hp = temp_hp;
            p.shield_hp = shield_hp;
            p.alive = alive != 0;
            p.blocking = blocking != 0;
            p.stun_timer = if stun != 0 { 0.1 } else { 0.0 };
            p.poison_timer = if poison != 0 { 0.1 } else { 0.0 };
            p.silence_timer = if silence != 0 { 0.1 } else { 0.0 };
            p.slow_timer = if slow != 0 { 0.1 } else { 0.0 };
            p.score = score;
        }
        // пули
        let nb = r.u32();
        self.bullets.clear();
        for _ in 0..nb.min(512) {
            let id = r.u32();
            let pos = r.vec3();
            let radius = r.f32();
            let from = r.u8();
            let damage = r.f32();
            let vel = r.vec3();
            self.bullets.push(Bullet {
                id,
                pos,
                vel,
                radius,
                damage,
                life: 1.0,
                from_player: from,
                dead: false,
                ricochet_left: 0,
                pierce_left: 0,
                explosive: false,
                homing: 0.0,
                bounce_dmg_mult: 1.0,
                bounce_speed_keep: 1.0,
                pierce_platforms: false,
                dist_traveled: 0.0,
                dist_dmg_growth: 0.0,
                owner_idx: from,
            });
        }
        // сущности
        let ne = r.u32();
        self.entities.clear();
        for _ in 0..ne.min(256) {
            let kind = r.u8();
            let pos = r.vec3();
            let radius = r.f32();
            let owner = r.u8();
            let kind = match kind {
                1 => EntityKind::Bomb,
                2 => EntityKind::Saw,
                3 => EntityKind::Shockwave,
                4 => EntityKind::Supernova,
                _ => EntityKind::Cloud,
            };
            self.entities.push(Entity {
                kind,
                pos,
                vel: Vec3::ZERO,
                t: 0.0,
                dur: 1.0,
                radius,
                dmg: 0.0,
                owner,
                tick_timer: 0.0,
            });
        }
        // эффекты
        let nf = r.u32();
        self.effects.clear();
        for _ in 0..nf.min(256) {
            let pos = r.vec3();
            let radius = r.f32();
            let k = r.f32();
            let color = r.color();
            self.effects.push(Effect {
                pos,
                t: k * 0.3,
                dur: 0.3,
                max_radius: radius,
                color,
            });
        }
        // предложения карт проигравшего и его выбор
        let no = r.u8();
        let mut offers = Vec::new();
        for _ in 0..no {
            offers.push(r.u8() as usize);
        }
        self.loser_offers = offers;
        self.loser_pick = r.i8();
        // настройки матча от хоста (0 раундов = ∞)
        let rounds = r.u8();
        self.rounds_to_win = if rounds == 0 { u32::MAX } else { rounds as u32 };
        let pal = r.u8();
        if (pal as usize) < COLOR_PALETTES.len() {
            self.palette_idx = pal as usize;
        }
    }
}

// ============================ Рендер ============================

impl Game {
    /// Цвет игрока по его слоту (палитра выбирается в меню)
    fn player_color(&self, i: usize) -> Color {
        COLOR_PALETTES[self.palette_idx % COLOR_PALETTES.len()].1[i % 8]
    }

    /// Цвет пули: 255 — враг (SP), иначе — цвет игрока-владельца
    fn bullet_color(&self, from: u8) -> Color {
        if from == 255 {
            ENEMY_BULLET_COLOR
        } else {
            self.player_color(from as usize)
        }
    }

    fn text(&self, s: &str, x: f32, y: f32, size: u16, color: Color) {
        draw_text_ex(
            s,
            x,
            y,
            TextParams {
                font: Some(&self.font),
                font_size: size,
                color,
                ..Default::default()
            },
        );
    }

    fn text_bold(&self, s: &str, x: f32, y: f32, size: u16, color: Color) {
        draw_text_ex(
            s,
            x,
            y,
            TextParams {
                font: Some(&self.font_bold),
                font_size: size,
                color,
                ..Default::default()
            },
        );
    }

    fn text_center(&self, s: &str, y: f32, size: u16, color: Color) {
        let w = measure_text(s, Some(&self.font), size, 1.0).width;
        self.text(s, (screen_width() - w) * 0.5, y, size, color);
    }

    fn text_center_bold(&self, s: &str, y: f32, size: u16, color: Color) {
        let w = measure_text(s, Some(&self.font_bold), size, 1.0).width;
        self.text_bold(s, (screen_width() - w) * 0.5, y, size, color);
    }

    fn render(&mut self) {
        self.ensure_rt();
        let world_phase = matches!(
            self.phase,
            Phase::SpFight | Phase::SpCards | Phase::PvpFight | Phase::PvpRoundEnd | Phase::PvpMapPick | Phase::PvpCards | Phase::PvpMatchOver
        );
        if world_phase && !self.players.is_empty() && self.local_idx < self.players.len() {
            // мир рисуется в render target, затем композит с блумом на экран
            self.render_world();
        } else {
            clear_background(SKY);
            if world_phase {
                // клиент ещё не появился в снапшоте хоста — экран ожидания
                draw_rectangle(
                    0.0,
                    0.0,
                    screen_width(),
                    screen_height(),
                    Color::new(0.0, 0.0, 0.0, 0.55),
                );
                self.text_center_bold("ПОДКЛЮЧЕНИЕ К МАТЧУ…", screen_height() * 0.45, 36, WHITE);
            }
        }
        match self.phase {
            Phase::Menu => self.render_menu(),
            Phase::HostWait => self.render_host_wait(),
            Phase::ClientSearch => self.render_client_search(),
            Phase::SpMapPick => self.render_map_pick(true, 0),
            Phase::SpFight => {
                self.render_hud();
                if self.paused {
                    draw_rectangle(
                        0.0,
                        0.0,
                        screen_width(),
                        screen_height(),
                        Color::new(0.0, 0.0, 0.0, 0.5),
                    );
                    self.text_center_bold("ПАУЗА", screen_height() * 0.4, 48, WHITE);
                    self.text_center("ESC — продолжить", screen_height() * 0.4 + 60.0, 22, LIGHTGRAY);
                }
            }
            Phase::SpCards => self.render_sp_cards(),
            Phase::SpGameOver => self.render_game_over(),
            Phase::PvpFight => self.render_hud(),
            Phase::PvpRoundEnd => {
                self.render_hud();
                let winner_idx = (0..self.players.len()).find(|&i| {
                    i as u8 != self.loser && self.players[i].alive && !self.players[i].inactive
                });
                draw_rectangle(
                    0.0,
                    screen_height() * 0.35,
                    screen_width(),
                    120.0,
                    Color::new(0.0, 0.0, 0.0, 0.55),
                );
                match winner_idx {
                    Some(w) => self.text_center_bold(
                        &format!("РАУНД {} ВЫИГРАЛ: ИГРОК {}", self.round, w + 1),
                        screen_height() * 0.38,
                        34,
                        self.player_color(w),
                    ),
                    None => self.text_center_bold(
                        &format!("РАУНД {} ЗАВЕРШЁН", self.round),
                        screen_height() * 0.38,
                        34,
                        GOLD,
                    ),
                }
                self.text_center("Следующую карту и улучшение выбирает проигравший...", screen_height() * 0.38 + 50.0, 20, WHITE);
            }
            Phase::PvpMapPick => {
                // who: 0 — ждём проигравшего, 1 — хост выбирает, 2+ — выбираем мы
                let who = if self.loser != self.local_idx as u8 {
                    0
                } else if self.role == Role::Host && self.loser == 0 {
                    1
                } else {
                    self.local_idx + 1
                };
                self.render_map_pick(false, who);
            }
            Phase::PvpCards => self.render_pvp_cards(),
            Phase::PvpMatchOver => self.render_match_over(),
            Phase::Disconnected => self.render_disconnected(),
        }
    }

    fn render_world(&mut self) {
        let me = &self.players[self.local_idx.min(self.players.len() - 1)];
        let eye = me.eye();
        let dir = me.look_dir();
        let cam = Camera3D {
            position: eye,
            target: eye + dir,
            up: Vec3::new(0.0, 1.0, 0.0),
            fovy: 70.0f32.to_radians(),
            render_target: Some(self.scene_rt.clone()),
            ..Default::default()
        };
        set_camera(&cam);
        clear_background(SKY); // чистит цвет + depth рендер-таргета

        // платформы
        for plat in self.platforms.iter() {
            draw_cube(plat.pos, plat.size, None, plat.color);
        }

        // враги (SP) — шарик + выпученные глаза, смотрят на игрока
        let player_pos = self
            .players
            .first()
            .map(|p| p.pos)
            .unwrap_or(Vec3::ZERO);
        for e in self.enemies.iter() {
            let c = if e.hit_flash > 0.0 { WHITE } else { e.color };
            draw_sphere(e.pos, ENEMY_RADIUS, None, c);
            draw_sphere_wires(e.pos, ENEMY_RADIUS + 0.02, None, Color::new(0.0, 0.0, 0.0, 0.35));
            draw_eyes(e.pos, ENEMY_RADIUS, player_pos - e.pos);
        }

        // другие игроки (PvP)
        if self.role != Role::Single {
            for i in 0..self.players.len() {
                if i == self.local_idx || !self.players[i].alive {
                    continue;
                }
                let p = &self.players[i];
                let color = self.player_color(i);
                // тело — шарик (как у врагов)
                let ball_center = p.pos + Vec3::new(0.0, -0.3, 0.0);
                let ball_r = 0.6;
                draw_sphere(ball_center, ball_r, None, color);
                draw_sphere_wires(ball_center, ball_r + 0.02, None, Color::new(0.0, 0.0, 0.0, 0.35));
                // выпученные глаза — показывают, куда смотрит игрок
                let fwd = Vec3::new(p.yaw.sin(), 0.0, -p.yaw.cos());
                draw_eyes(ball_center, ball_r, fwd);
                // индикатор блока
                if p.blocking {
                    draw_sphere_wires(p.pos + Vec3::new(0.0, 0.2, 0.0), 1.1, None, Color::new(0.4, 0.8, 1.0, 0.6));
                }
                // HP над головой
                let frac = (p.hp / p.max_hp).clamp(0.0, 1.0);
                let bar_y = p.pos.y + 1.5;
                draw_line_3d(
                    Vec3::new(p.pos.x - 0.5, bar_y, p.pos.z),
                    Vec3::new(p.pos.x + 0.5, bar_y, p.pos.z),
                    Color::new(0.1, 0.1, 0.1, 0.8),
                );
                draw_line_3d(
                    Vec3::new(p.pos.x - 0.5, bar_y, p.pos.z),
                    Vec3::new(p.pos.x - 0.5 + frac, bar_y, p.pos.z),
                    if frac > 0.5 { GREEN } else { RED },
                );
            }
        }

        // пули + постоянные трассы (история полёта)
        for b in self.bullets.iter() {
            let c = self.bullet_color(b.from_player);
            draw_sphere(b.pos, b.radius, None, c);
        }
        // трассы: polyline по сохранённым точкам, мёртвые затухают
        for t in self.trails.iter() {
            if t.pts.len() < 2 {
                continue;
            }
            let alpha = if t.dead {
                (t.fade / 1.2).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let c = Color::new(t.color.r, t.color.g, t.color.b, alpha * 0.8);
            let mut prev = t.pts[0];
            for &pt in t.pts.iter().skip(1) {
                draw_line_3d(prev, pt, c);
                prev = pt;
            }
        }

        // сущности
        for e in self.entities.iter() {
            match e.kind {
                EntityKind::Cloud => {
                    draw_sphere(e.pos, e.radius, None, Color::new(0.3, 0.9, 0.3, 0.30));
                }
                EntityKind::Bomb => {
                    draw_sphere(e.pos, 0.3, None, Color::new(0.15, 0.15, 0.18, 1.0));
                    draw_sphere_wires(e.pos, 0.34, None, RED);
                }
                EntityKind::Saw => {
                    draw_cube(e.pos, Vec3::new(0.9, 0.12, 0.9), None, Color::new(0.75, 0.75, 0.8, 1.0));
                    draw_cube_wires(e.pos, Vec3::new(1.0, 0.14, 1.0), WHITE);
                }
                EntityKind::Shockwave => {
                    let k = (e.t / e.dur).clamp(0.0, 1.0);
                    draw_sphere_wires(e.pos, e.radius * k, None, Color::new(1.0, 0.8, 0.2, 1.0 - k));
                }
                EntityKind::Supernova => {
                    let k = (e.t / e.dur).clamp(0.0, 1.0);
                    draw_sphere_wires(e.pos, e.radius * (1.0 - k * 0.5), None, Color::new(0.7, 0.3, 1.0, 1.0 - k));
                }
            }
        }

        // эффекты (вспышки, взрывы)
        for f in self.effects.iter() {
            let k = (f.t / f.dur).clamp(0.0, 1.0);
            let r = f.max_radius * (0.3 + 0.7 * k);
            let c = Color::new(f.color.r, f.color.g, f.color.b, f.color.a * (1.0 - k));
            draw_sphere(f.pos, r, None, c);
        }

        set_default_camera();

        // композит на экран: базовая картинка + свечение яркого (блум)
        gl_use_material(&self.bloom_mat);
        draw_texture_ex(
            &self.scene_rt.texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                ..Default::default()
            },
        );
        gl_use_default_material();
    }
}

// ============================ HUD ============================

impl Game {
    fn render_hud(&mut self) {
        let sw = screen_width();
        let sh = screen_height();

        // FPS-счётчик
        let fps = get_fps();
        let fps_color = if fps >= 50 {
            GREEN
        } else if fps >= 30 {
            YELLOW
        } else {
            RED
        };
        self.text_bold(&format!("FPS: {}", fps), 12.0, 10.0, 22, fps_color);

        // прицел
        let cx = sw * 0.5;
        let cy = sh * 0.5;
        let cc = Color::new(1.0, 1.0, 1.0, 0.9);
        draw_line(cx - 12.0, cy, cx - 5.0, cy, 2.0, cc);
        draw_line(cx + 5.0, cy, cx + 12.0, cy, 2.0, cc);
        draw_line(cx, cy - 12.0, cx, cy - 5.0, 2.0, cc);
        draw_line(cx, cy + 5.0, cx, cy + 12.0, 2.0, cc);
        draw_rectangle(cx - 1.5, cy - 1.5, 3.0, 3.0, cc);

        if self.players.is_empty() || self.local_idx >= self.players.len() {
            // ещё не подключены — HUD не рисуем (не показываем чужие данные)
            return;
        }
        let me = &self.players[self.local_idx.min(self.players.len() - 1)];

        // статус-эффекты
        let mut statuses = Vec::new();
        if me.poison_timer > 0.0 {
            statuses.push("Яд");
        }
        if me.slow_timer > 0.0 {
            statuses.push("Замедление");
        }
        if me.stun_timer > 0.0 {
            statuses.push("Оглушение");
        }
        if me.silence_timer > 0.0 {
            statuses.push("Тишина");
        }
        if me.blocking {
            statuses.push("БЛОК");
        }
        if !statuses.is_empty() {
            self.text_bold(&statuses.join(" · "), 12.0, 40.0, 18, ORANGE);
        }

        // полоса HP
        let bar_w = 300.0;
        let bar_h = 22.0;
        let bx = 12.0;
        let by = sh - 40.0;
        draw_rectangle(bx - 2.0, by - 2.0, bar_w + 4.0, bar_h + 4.0, Color::new(0.0, 0.0, 0.0, 0.6));
        let frac = (me.hp / me.max_hp).clamp(0.0, 1.0);
        let hp_color = if frac > 0.5 {
            GREEN
        } else if frac > 0.25 {
            YELLOW
        } else {
            RED
        };
        draw_rectangle(bx, by, bar_w * frac, bar_h, hp_color);
        if me.temp_hp > 0.0 {
            let tf = (me.temp_hp / me.max_hp).clamp(0.0, 0.5);
            draw_rectangle(bx + bar_w * frac, by, bar_w * tf, bar_h, Color::new(1.0, 1.0, 1.0, 0.85));
        }
        if me.shield_hp > 0.0 {
            draw_rectangle_lines(bx - 3.0, by - 3.0, bar_w + 6.0, bar_h + 6.0, 2.0, Color::new(0.4, 0.7, 1.0, 0.9));
        }
        self.text(
            &format!("HP: {} / {}", me.hp.max(0.0) as i32, me.max_hp as i32),
            bx + 6.0,
            by + 3.0,
            15,
            WHITE,
        );

        // выбранные карты (справа внизу)
        let n = me.owned.len().min(8);
        for (i, title) in me.owned.iter().rev().take(n).enumerate() {
            self.text(&format!("• {}", title), sw - 220.0, sh - 30.0 - i as f32 * 20.0, 14, LIGHTGRAY);
        }

        // PvP-информация
        if self.role != Role::Single && !self.players.is_empty() {
            let map_name = if self.map_idx < self.maps.len() { self.maps[self.map_idx].name } else { "?" };
            self.text_center_bold(
                &format!("Раунд {}   {}", self.round, map_name),
                12.0,
                22,
                WHITE,
            );
            // таблица всех игроков (справа сверху)
            let sx = sw - 190.0;
            let mut sy = 44.0;
            self.text("Игроки", sx, sy - 20.0, 15, LIGHTGRAY);
            sy += 4.0;
            for (i, p) in self.players.iter().enumerate() {
                let tag = if i == self.local_idx { " ◄ вы" } else { "" };
                let st = if p.inactive {
                    " (off)"
                } else if !p.alive {
                    " ✝"
                } else {
                    ""
                };
                self.text(
                    &format!("{}: {}{}{}", i + 1, p.score, tag, st),
                    sx,
                    sy,
                    15,
                    self.player_color(i),
                );
                if !p.inactive {
                    // мини-полоса HP
                    let bw = 54.0;
                    let hfrac = (p.hp / p.max_hp).clamp(0.0, 1.0);
                    draw_rectangle(sx + bw + 34.0, sy + 2.0, bw, 11.0, Color::new(0.0, 0.0, 0.0, 0.6));
                    draw_rectangle(
                        sx + bw + 34.0,
                        sy + 2.0,
                        bw * hfrac,
                        11.0,
                        if p.alive { self.player_color(i) } else { DARKGRAY },
                    );
                }
                sy += 22.0;
            }
        } else if self.role == Role::Single {
            self.text_center_bold(&format!("Волна {}", self.wave), 12.0, 22, WHITE);
            self.text_center(&format!("Врагов: {}", self.enemies.len()), 38.0, 16, LIGHTGRAY);
        }
    }
}

// ============================ Экраны ============================

impl Game {
    fn wrap_text(&self, text: &str, size: u16, max_w: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut cur = String::new();
        for word in text.split(' ') {
            let test = if cur.is_empty() {
                word.to_string()
            } else {
                format!("{} {}", cur, word)
            };
            let w = measure_text(&test, Some(&self.font), size, 1.0).width;
            if w > max_w && !cur.is_empty() {
                lines.push(cur);
                cur = word.to_string();
            } else {
                cur = test;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        lines
    }

    fn draw_card(&mut self, x: f32, y: f32, w: f32, h: f32, title: &str, desc: &str, hint: &str, highlight: bool) {
        let bg = if highlight {
            Color::new(0.25, 0.3, 0.42, 0.97)
        } else {
            Color::new(0.13, 0.15, 0.22, 0.97)
        };
        draw_rectangle(x, y, w, h, bg);
        draw_rectangle_lines(x, y, w, h, 2.0, if highlight { GOLD } else { LIGHTGRAY });
        // заголовок (с переносом на 2 строки если длинный)
        let mut ty = y + 16.0;
        let title_lines = self.wrap_text(title, 20, w - 20.0);
        for tl in title_lines.iter().take(2) {
            let tw = measure_text(tl, Some(&self.font_bold), 20, 1.0).width;
            self.text_bold(tl, x + (w - tw) * 0.5, ty, 20, GOLD);
            ty += 24.0;
        }
        ty += 8.0;
        let desc_lines = self.wrap_text(desc, 15, w - 20.0);
        for dl in desc_lines.iter().take(6) {
            self.text(dl, x + 12.0, ty, 15, WHITE);
            ty += 19.0;
        }
        if !hint.is_empty() {
            self.text_bold(hint, x + 12.0, y + h - 28.0, 16, Color::new(0.6, 1.0, 0.6, 1.0));
        }
    }

    fn draw_map_preview(&mut self, bx: f32, by: f32, bw: f32, bh: f32, map_idx: usize) {
        if map_idx >= self.maps.len() {
            return;
        }
        let m = &self.maps[map_idx];
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_z = f32::MAX;
        let mut max_z = f32::MIN;
        for p in m.platforms.iter() {
            min_x = min_x.min(p.pos.x - p.size.x * 0.5);
            max_x = max_x.max(p.pos.x + p.size.x * 0.5);
            min_z = min_z.min(p.pos.z - p.size.z * 0.5);
            max_z = max_z.max(p.pos.z + p.size.z * 0.5);
        }
        let rx = (max_x - min_x).max(1.0);
        let rz = (max_z - min_z).max(1.0);
        let s = (bw / rx).min(bh / rz) * 0.9;
        let ox = bx + (bw - rx * s) * 0.5;
        let oy = by + (bh - rz * s) * 0.5;
        for p in m.platforms.iter() {
            let px = ox + (p.pos.x - p.size.x * 0.5 - min_x) * s;
            let py = oy + (p.pos.z - p.size.z * 0.5 - min_z) * s;
            draw_rectangle(px, py, p.size.x * s, p.size.z * s, p.color);
        }
    }

    fn render_menu(&mut self) {
        let sh = screen_height();
        self.text_center_bold("FPS АРЕНА", sh * 0.16, 56, WHITE);
        self.text_center("платформенный шутер", sh * 0.16 + 64.0, 22, LIGHTGRAY);
        self.text_center(
            &format!(
                "Q/E — раундов до победы: {}    ·    C/V — цвета игроков: {}",
                rounds_label(self.rounds_to_win),
                COLOR_PALETTES[self.palette_idx].0
            ),
            sh * 0.16 + 100.0,
            20,
            GOLD,
        );
        let y = sh * 0.38;
        self.text_center_bold("1 — Одиночная игра", y, 26, Color::new(0.6, 1.0, 0.6, 1.0));
        self.text_center_bold("2 — Хост (LAN, до 8 игроков)", y + 44.0, 26, Color::new(0.6, 1.0, 0.6, 1.0));
        self.text_center_bold("3 — Подключиться к игре", y + 88.0, 26, Color::new(0.6, 1.0, 0.6, 1.0));
        if !self.msg.is_empty() {
            self.text_center_bold(&self.msg, y + 140.0, 20, RED);
        }
        self.text_center("F11 — полный экран · ESC — выход", y + 180.0, 18, LIGHTGRAY);
        self.text_center(
            "WASD — движение · мышь — обзор · ЛКМ — огонь · ПКМ — блок · Space — прыжок · Shift — бег",
            sh - 60.0,
            16,
            LIGHTGRAY,
        );
        self.text_center(
            &format!("Подключение по IP: запустите второго игрока с аргументом --connect <ip>"),
            sh - 36.0,
            14,
            DARKGRAY,
        );
    }

    fn render_host_wait(&mut self) {
        let sh = screen_height();
        let n = if let Some(net) = self.net.as_ref() {
            net.client_count()
        } else {
            0
        };
        self.text_center_bold("ОЖИДАНИЕ ИГРОКОВ...", sh * 0.35, 36, WHITE);
        self.text_center(
            &format!("Подключено: {} / {}  ·  Ваш IP: {}  ·  порт {}", n, MAX_PLAYERS, self.lan_ip, PORT),
            sh * 0.35 + 60.0,
            22,
            Color::new(0.6, 1.0, 0.6, 1.0),
        );
        self.text_center(
            "Игроки: меню → «3 — Подключиться» (игра найдётся в LAN автоматически)",
            sh * 0.35 + 96.0,
            18,
            LIGHTGRAY,
        );
        self.text_center(
            &format!("Или запустите его так: fp_platformer --connect {}", self.lan_ip),
            sh * 0.35 + 124.0,
            18,
            LIGHTGRAY,
        );
        self.text_center("ESC — отмена", sh * 0.35 + 170.0, 18, DARKGRAY);
    }

    fn render_client_search(&mut self) {
        let sh = screen_height();
        match &self.connect_arg {
            Some(ip) => {
                self.text_center_bold(&format!("ПОДКЛЮЧЕНИЕ К {}...", ip), sh * 0.4, 32, WHITE);
            }
            None => {
                self.text_center_bold("ПОИСК ИГРЫ В ЛОКАЛЬНОЙ СЕТИ...", sh * 0.4, 32, WHITE);
                self.text_center("Убедитесь, что хост запустил игру в режиме «2 — Хост»", sh * 0.4 + 50.0, 18, LIGHTGRAY);
            }
        }
        self.text_center("ESC — отмена", sh * 0.4 + 100.0, 18, DARKGRAY);
    }

    fn render_map_pick(&mut self, sp: bool, who: usize) {
        let sh = screen_height();
        let title = if sp {
            "ВЫБОР КАРТЫ — клавиши 1–6 или клик".to_string()
        } else if who == 0 {
            format!("ИГРОК {} ВЫБИРАЕТ КАРТУ...", self.loser as usize + 1)
        } else if who == 1 {
            "ПРОИГРАВШИЙ ВЫБИРАЕТ КАРТУ — клавиши 1–6".to_string()
        } else {
            "ВЫБИРАЕТЕ КАРТУ — клавиши 1–6".to_string()
        };
        self.text_center_bold(&title, sh * 0.12, 30, GOLD);
        let rects = map_pick_rects();
        for (i, r) in rects.iter().enumerate() {
            if i >= self.maps.len() {
                break;
            }
            let interactive = sp || who > 0;
            let highlight = interactive && i < 6;
            self.draw_map_preview(r.0, r.1, r.2, r.3 * 0.62, i);
            draw_rectangle_lines(r.0, r.1, r.2, r.3, 2.0, if highlight { GOLD } else { LIGHTGRAY });
            draw_rectangle(r.0, r.1 + r.3 * 0.62, r.2, r.3 * 0.38, Color::new(0.1, 0.12, 0.18, 0.9));
            let tw = measure_text(self.maps[i].name, Some(&self.font_bold), 18, 1.0).width;
            self.text_bold(self.maps[i].name, r.0 + (r.2 - tw) * 0.5, r.1 + r.3 * 0.62 + 10.0, 18, WHITE);
            self.text_bold(&format!("{}", i + 1), r.0 + 8.0, r.1 + 6.0, 18, if highlight { GOLD } else { LIGHTGRAY });
        }
        if !sp {
            let scores: Vec<String> = self
                .players
                .iter()
                .enumerate()
                .map(|(i, p)| format!("{}: {}", i + 1, p.score))
                .collect();
            self.text_center(
                &format!("Счёт: {}  ·  Раунд {}", scores.join("   "), self.round),
                sh * 0.9,
                18,
                LIGHTGRAY,
            );
        }
    }

    fn render_sp_cards(&mut self) {
        let sh = screen_height();
        self.text_center_bold(
            &format!("ВОЛНА {} ПРОЙДЕНА — ВЫБЕРИТЕ КАРТУ", self.wave),
            sh * 0.14,
            32,
            GOLD,
        );
        let rects = card_rects();
        for (i, r) in rects.iter().enumerate() {
            if i >= self.sp_offers.len() {
                break;
            }
            let c = &self.cards[self.sp_offers[i]];
            self.draw_card(r.0, r.1, r.2, r.3, c.title, c.desc, &format!("[{}]", i + 1), false);
        }
    }

    fn render_pvp_cards(&mut self) {
        let sh = screen_height();
        // карты видит и выбирает только проигравший
        if self.loser != self.local_idx as u8 {
            self.text_center_bold(
                &format!("ПРОИГРАВШИЙ (ИГРОК {}) ВЫБИРАЕТ УЛУЧШЕНИЕ...", self.loser + 1),
                sh * 0.4,
                30,
                GOLD,
            );
            self.text_center("Победитель ждёт — улучшение получает только проигравший", sh * 0.4 + 44.0, 18, LIGHTGRAY);
            return;
        }
        self.text_center_bold("ВЫ ПРОИГРАЛИ — ВЫБЕРИТЕ УЛУЧШЕНИЕ · клавиши 1–5", sh * 0.1, 28, GOLD);
        let rects = card_rects();
        let offers = self.loser_offers.clone();
        for (i, r) in rects.iter().enumerate() {
            if i >= offers.len() {
                break;
            }
            let c = &self.cards[offers[i]];
            let picked = self.loser_pick == i as i8;
            self.draw_card(r.0, r.1, r.2, r.3, c.title, c.desc, &format!("[{}]", i + 1), picked);
        }
        let status = if self.loser_pick >= 0 {
            "Карта выбрана — начинаем раунд..."
        } else {
            "Выберите одну из 5 карт"
        };
        self.text_center(status, sh * 0.9, 20, if self.loser_pick >= 0 { GREEN } else { WHITE });
    }

    fn render_game_over(&mut self) {
        let sh = screen_height();
        draw_rectangle(0.0, 0.0, screen_width(), sh, Color::new(0.0, 0.0, 0.0, 0.6));
        self.text_center_bold("ИГРА ОКОНЧЕНА", sh * 0.35, 52, RED);
        self.text_center(&format!("Волна {}  ·  Убийств: {}", self.wave, self.kills), sh * 0.35 + 70.0, 26, WHITE);
        self.text_center("R — заново  ·  ESC — меню", sh * 0.35 + 120.0, 20, LIGHTGRAY);
    }

    fn render_match_over(&mut self) {
        let sh = screen_height();
        draw_rectangle(0.0, 0.0, screen_width(), sh, Color::new(0.0, 0.0, 0.0, 0.6));
        // победитель: первый с максимальным счётом (при ∞ матч может
        // завершиться досрочно по ESC — победитель всё равно по очкам)
        let widx = self
            .players
            .iter()
            .enumerate()
            .max_by_key(|(_, p)| p.score)
            .map(|(i, _)| i)
            .unwrap_or(0);
        self.text_center_bold("МАТЧ ОКОНЧЕН", sh * 0.3, 48, GOLD);
        self.text_center_bold(
            &format!("Победил: ИГРОК {}", widx + 1),
            sh * 0.3 + 64.0,
            34,
            self.player_color(widx),
        );
        let scores: Vec<String> = self
            .players
            .iter()
            .enumerate()
            .map(|(i, p)| format!("{}: {}", i + 1, p.score))
            .collect();
        self.text_center(
            &format!("Счёт   {}", scores.join("   ")),
            sh * 0.3 + 116.0,
            24,
            LIGHTGRAY,
        );
        self.text_center("R или ESC — в меню", sh * 0.3 + 160.0, 20, LIGHTGRAY);
    }

    fn render_disconnected(&mut self) {
        let sh = screen_height();
        draw_rectangle(0.0, 0.0, screen_width(), sh, Color::new(0.0, 0.0, 0.0, 0.6));
        self.text_center_bold("СОЕДИНЕНИЕ ЗАКРЫТО", sh * 0.35, 40, RED);
        if !self.msg.is_empty() {
            self.text_center(&self.msg, sh * 0.35 + 56.0, 22, WHITE);
        }
        self.text_center("Enter — в меню", sh * 0.35 + 100.0, 20, LIGHTGRAY);
    }
}

// ============================ Точка входа ============================

fn window_conf() -> Conf {
    Conf {
        window_title: "FPS Арена — платформенный шутер".to_owned(),
        window_width: 1280,
        window_height: 720,
        fullscreen: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut g = Game::new();
    g.sfx = sfx::load_all().await;
    if g.fullscreen {
        set_fullscreen(true);
    }
    if let Some(ip) = g.connect_arg.clone() {
        g.start_client(Some(ip));
    }
    loop {
        let dt = get_frame_time().min(0.05);
        g.frame(dt);
        next_frame().await;
    }
}
