use macroquad::prelude::*;
use std::f32::consts::PI;

// ============================ Платформы / карты ============================

#[derive(Clone, Copy)]
pub struct Platform {
    pub pos: Vec3,
    pub size: Vec3, // полные размеры
    pub color: Color,
}

impl Platform {
    pub fn half(&self) -> Vec3 {
        self.size * 0.5
    }
}

pub struct MapDef {
    pub name: &'static str,
    pub platforms: Vec<Platform>,
    /// (позиция, yaw) для игроков 0 и 1
    pub spawns: [(Vec3, f32); 2],
}

impl MapDef {
    /// Точка появления игрока `idx` (всего игроков `total`).
    /// Для слотов 0–1 — захардкоженные спавны, остальные — по кругу
    /// на земле, лицом к центру арены.
    pub fn spawn_for(&self, idx: usize, total: usize) -> (Vec3, f32) {
        if idx < self.spawns.len() {
            return self.spawns[idx];
        }
        // земля — первая (самая большая) платформа
        let ground = &self.platforms[0];
        let top = ground.pos.y + ground.size.y * 0.5;
        let rx = (ground.size.x * 0.5 - 2.5).max(3.0);
        let rz = (ground.size.z * 0.5 - 2.5).max(3.0);
        let r = rx.min(rz);
        // угол: равномерное распределение со сдвигом, чтобы не совпадать
        let extra = (total.saturating_sub(2)).max(1) as f32;
        let a = (idx - 2) as f32 / extra * std::f32::consts::TAU + 0.6;
        let x = a.sin() * r;
        let z = -a.cos() * r;
        let pos = Vec3::new(x, top + 0.95, z);
        // смотреть в центр: forward = (sin yaw, 0, -cos yaw) ~ (-x, -z)
        let yaw = (-x).atan2(z);
        (pos, yaw)
    }
}

fn plat(x: f32, y: f32, z: f32, sx: f32, sy: f32, sz: f32, c: Color) -> Platform {
    Platform {
        pos: Vec3::new(x, y, z),
        size: Vec3::new(sx, sy, sz),
        color: c,
    }
}

const GROUND_C: Color = Color::new(0.35, 0.45, 0.36, 1.0);
const STONE_C: Color = Color::new(0.55, 0.55, 0.58, 1.0);
const DARK_STONE: Color = Color::new(0.4, 0.4, 0.45, 1.0);

pub fn maps() -> Vec<MapDef> {
    let mut m = Vec::new();

    // 0. Спираль
    {
        let mut p = vec![plat(0.0, 0.0, 0.0, 40.0, 1.0, 40.0, GROUND_C)];
        for k in 0..8u32 {
            let a = k as f32 * std::f32::consts::PI / 4.0;
            let top = 1.5 + k as f32 * 1.5;
            p.push(plat(
                7.0 * a.sin(),
                top - 0.25,
                -7.0 * a.cos(),
                4.0,
                0.5,
                4.0,
                MAROON,
            ));
        }
        p.push(plat(0.0, 13.25, -7.0, 6.0, 0.5, 6.0, GOLD));
        p.push(plat(-12.0, 5.0, 8.0, 3.0, 0.5, 3.0, PURPLE));
        p.push(plat(11.0, 8.0, -13.0, 3.0, 0.5, 3.0, DARKPURPLE));
        m.push(MapDef {
            name: "Спираль",
            platforms: p,
            spawns: [
                (Vec3::new(0.0, 1.4, -12.0), std::f32::consts::PI),
                (Vec3::new(0.0, 1.4, 12.0), 0.0),
            ],
        });
    }

    // 1. Арена — плоскость с колоннами
    {
        let mut p = vec![plat(0.0, 0.0, 0.0, 36.0, 1.0, 36.0, GROUND_C)];
        for (x, z) in [(-8.0, -8.0), (8.0, 8.0), (-8.0, 8.0), (8.0, -8.0)] {
            p.push(plat(x, 2.5, z, 2.0, 5.0, 2.0, STONE_C));
        }
        p.push(plat(0.0, 6.0, 0.0, 6.0, 0.5, 6.0, GOLD));
        m.push(MapDef {
            name: "Арена",
            platforms: p,
            spawns: [
                (Vec3::new(0.0, 1.4, -14.0), 0.0),
                (Vec3::new(0.0, 1.4, 14.0), PI),
            ],
        });
    }

    // 2. Башни — две башни с лестницами и мостом
    {
        let mut p = vec![plat(0.0, 0.0, 0.0, 30.0, 1.0, 30.0, GROUND_C)];
        // Левая башня (ступенчатая лестница вверх)
        for i in 0..5 {
            p.push(plat(-10.0, 1.0 + i as f32 * 1.4, -6.0 + i as f32 * 3.0, 4.0, 0.6, 3.0, STONE_C));
        }
        p.push(plat(-10.0, 7.5, 8.0, 5.0, 0.6, 5.0, DARK_STONE));
        // Правая башня
        for i in 0..5 {
            p.push(plat(10.0, 1.0 + i as f32 * 1.4, 6.0 - i as f32 * 3.0, 4.0, 0.6, 3.0, STONE_C));
        }
        p.push(plat(10.0, 7.5, -8.0, 5.0, 0.6, 5.0, DARK_STONE));
        // Мост
        p.push(plat(0.0, 7.5, 0.0, 12.0, 0.6, 3.0, GOLD));
        m.push(MapDef {
            name: "Башни",
            platforms: p,
            spawns: [
                (Vec3::new(-10.0, 8.7, 8.0), PI),
                (Vec3::new(10.0, 8.7, -8.0), 0.0),
            ],
        });
    }

    // 3. Острова — парящие платформы, пропасть внизу
    {
        let mut p = Vec::new();
        p.push(plat(0.0, 0.0, -12.0, 8.0, 1.0, 8.0, GROUND_C));
        p.push(plat(0.0, 0.0, 12.0, 8.0, 1.0, 8.0, GROUND_C));
        p.push(plat(-10.0, 2.0, 0.0, 6.0, 1.0, 6.0, PURPLE));
        p.push(plat(10.0, 2.0, 0.0, 6.0, 1.0, 6.0, DARKPURPLE));
        p.push(plat(0.0, 4.0, 0.0, 5.0, 1.0, 5.0, GOLD));
        p.push(plat(-6.0, 6.0, -6.0, 4.0, 0.6, 4.0, STONE_C));
        p.push(plat(6.0, 6.0, 6.0, 4.0, 0.6, 4.0, STONE_C));
        m.push(MapDef {
            name: "Острова",
            platforms: p,
            spawns: [
                (Vec3::new(0.0, 1.4, -12.0), 0.0),
                (Vec3::new(0.0, 1.4, 12.0), PI),
            ],
        });
    }

    // 4. Крепость — стены и коридоры
    {
        let mut p = vec![plat(0.0, 0.0, 0.0, 32.0, 1.0, 32.0, GROUND_C)];
        // внешние стены
        p.push(plat(0.0, 2.0, -16.0, 32.0, 4.0, 1.0, DARK_STONE));
        p.push(plat(0.0, 2.0, 16.0, 32.0, 4.0, 1.0, DARK_STONE));
        p.push(plat(-16.0, 2.0, 0.0, 1.0, 4.0, 32.0, DARK_STONE));
        p.push(plat(16.0, 2.0, 0.0, 1.0, 4.0, 32.0, DARK_STONE));
        // внутренние укрытия
        p.push(plat(-6.0, 1.5, -6.0, 4.0, 3.0, 1.0, STONE_C));
        p.push(plat(6.0, 1.5, 6.0, 4.0, 3.0, 1.0, STONE_C));
        p.push(plat(6.0, 1.5, -6.0, 1.0, 3.0, 4.0, STONE_C));
        p.push(plat(-6.0, 1.5, 6.0, 1.0, 3.0, 4.0, STONE_C));
        // центральная башня
        p.push(plat(0.0, 3.0, 0.0, 4.0, 6.0, 4.0, DARK_STONE));
        p.push(plat(0.0, 6.5, 0.0, 5.0, 0.6, 5.0, GOLD));
        m.push(MapDef {
            name: "Крепость",
            platforms: p,
            spawns: [
                (Vec3::new(0.0, 1.4, -12.0), 0.0),
                (Vec3::new(0.0, 1.4, 12.0), PI),
            ],
        });
    }

    // 5. Небо — платформы на разных высотах
    {
        let mut p = Vec::new();
        p.push(plat(0.0, 0.0, 0.0, 6.0, 1.0, 6.0, GROUND_C));
        let pts = [
            (-8.0, 1.5, -4.0),
            (8.0, 2.5, 4.0),
            (-6.0, 4.0, 6.0),
            (6.0, 5.0, -6.0),
            (0.0, 6.5, 8.0),
            (0.0, 7.5, -8.0),
            (-10.0, 3.0, 2.0),
            (10.0, 4.0, -2.0),
        ];
        for (i, (x, y, z)) in pts.iter().enumerate() {
            let c = if i % 2 == 0 { STONE_C } else { PURPLE };
            p.push(plat(*x, *y, *z, 4.0, 0.6, 4.0, c));
        }
        p.push(plat(0.0, 9.0, 0.0, 5.0, 0.6, 5.0, GOLD));
        m.push(MapDef {
            name: "Небо",
            platforms: p,
            spawns: [
                (Vec3::new(0.0, 1.4, 0.0), 0.0),
                (Vec3::new(0.0, 10.0, 0.0), PI),
            ],
        });
    }

    m
}

// ============================ Физика ============================

pub fn aabb_overlap(c1: Vec3, h1: Vec3, c2: Vec3, h2: Vec3) -> bool {
    (c1.x - c2.x).abs() < h1.x + h2.x
        && (c1.y - c2.y).abs() < h1.y + h2.y
        && (c1.z - c2.z).abs() < h1.z + h2.z
}

pub fn sphere_hits_aabb(c: Vec3, r: f32, center: Vec3, half: Vec3) -> bool {
    let d = Vec3::new(
        (c.x - center.x).abs() - half.x,
        (c.y - center.y).abs() - half.y,
        (c.z - center.z).abs() - half.z,
    );
    let outside = Vec3::new(d.x.max(0.0), d.y.max(0.0), d.z.max(0.0));
    outside.length_squared() <= r * r
}

pub const PLAYER_HALF: Vec3 = Vec3::new(0.4, 0.9, 0.4);
pub const EYE_HEIGHT: f32 = 0.7;
pub const GRAVITY: f32 = 25.0;

/// Движение игрока по одной оси с коллизиями. Возвращает true если была колонна.
pub fn move_axis(pos: &mut Vec3, vel: &Vec3, axis: usize, dt: f32, plats: &[Platform]) -> bool {
    let d = vel[axis] * dt;
    if d == 0.0 {
        return false;
    }
    pos[axis] += d;
    let mut hit = false;
    for plat in plats.iter() {
        let half = plat.half();
        if aabb_overlap(*pos, PLAYER_HALF, plat.pos, half) {
            if d > 0.0 {
                pos[axis] = plat.pos[axis] - half[axis] - PLAYER_HALF[axis] - 0.001;
            } else {
                pos[axis] = plat.pos[axis] + half[axis] + PLAYER_HALF[axis] + 0.001;
            }
            hit = true;
        }
    }
    hit
}

pub fn probe_ground(pos: Vec3, plats: &[Platform]) -> bool {
    let feet = pos.y - PLAYER_HALF.y;
    for plat in plats.iter() {
        let half = plat.half();
        let top = plat.pos.y + half.y;
        if top <= feet + 0.12
            && top >= feet - 0.05
            && (pos.x - plat.pos.x).abs() <= half.x + PLAYER_HALF.x - 0.05
            && (pos.z - plat.pos.z).abs() <= half.z + PLAYER_HALF.z - 0.05
        {
            return true;
        }
    }
    false
}

// ============================ Игрок ============================

/// Ввод игрока (для мультиплеера)
#[derive(Default, Clone, Copy)]
pub struct Input {
    pub fwd: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub run: bool,
    pub jump: bool,  // нажатие в этом кадре
    pub shoot: bool, // нажатие в этом кадре
    pub block: bool, // удерживается
    pub yaw: f32,
    pub pitch: f32,
}

impl Input {
    pub fn to_bits(&self) -> u32 {
        let mut b = 0u32;
        if self.fwd { b |= 1; }
        if self.back { b |= 2; }
        if self.left { b |= 4; }
        if self.right { b |= 8; }
        if self.run { b |= 16; }
        if self.jump { b |= 32; }
        if self.shoot { b |= 64; }
        if self.block { b |= 128; }
        b
    }
    pub fn from_bits(b: u32) -> Self {
        Input {
            fwd: b & 1 != 0,
            back: b & 2 != 0,
            left: b & 4 != 0,
            right: b & 8 != 0,
            run: b & 16 != 0,
            jump: b & 32 != 0,
            shoot: b & 64 != 0,
            block: b & 128 != 0,
            ..Default::default()
        }
    }
}

pub struct Player {
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub grounded: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub temp_hp: f32, // временные HP (Brawler)
    pub temp_hp_timer: f32,
    pub alive: bool,
    /// отключился от матча (слот сохраняется, в раунде не участвует)
    pub inactive: bool,
    pub score: u32,
    // --- боевые статы (прокачиваются картами) ---
    pub move_mult: f32,
    pub jump_mult: f32,
    pub dmg_mult: f32,
    pub cd_mult: f32,
    pub shots_add: i32,
    pub spread_add: f32,
    pub bullet_speed_mult: f32,
    pub bullet_radius_mult: f32,
    pub hp_cost_per_shot: f32,
    pub no_cd: bool,
    pub dist_dmg_growth: f32,
    pub armor_pct: f32,
    pub pristine: bool,
    pub decay: bool,
    pub thorns_pct: f32,
    pub phoenix: i32,
    pub lifesteal_flat: f32,
    pub leech_pct: f32,
    pub poison_dps: f32,
    pub poison_dur: f32,
    pub slow_pct: f32,
    pub slow_dur: f32,
    pub stun_dur: f32,
    pub knockback: f32,
    pub explosive_radius: f32,
    pub splash_dmg: f32,
    pub toxic_cloud: bool,
    pub ricochet: i32,
    pub bounce_dmg_mult: f32,
    pub bounce_speed_keep: f32,
    pub pierce_platforms: bool,
    pub homing: f32,
    pub regen: f32,
    pub aura_slow_pct: f32,
    pub aura_slow_radius: f32,
    pub drain_pct: f32,
    pub drain_radius: f32,
    pub temp_hp_on_hit: f32,
    pub temp_hp_dur: f32,
    pub speed_after_hit_mult: f32,
    pub speed_after_hit_timer: f32,
    pub speed_chasing_mult: f32,
    pub cd_reset_on_hit: bool,
    #[allow(dead_code)]
    pub cd_reset_chance: f32,
    pub speed_on_hit: bool,
    pub empowered_idle: f32,
    pub idle_timer: f32,
    pub dot_amount: f32, // отложенный урон (Распад)
    pub dot_timer: f32,
    pub owned: Vec<&'static str>, // выбранные карты (для HUD)
    pub shockwave_on_kill: f32,
    pub shield_on_kill: f32,
    pub shield_hp: f32, // Shields Up
    // --- рантайм ---
    pub fire_timer: f32,
    pub poison_timer: f32,
    pub poison_dps_in: f32,
    pub slow_timer: f32,
    pub slow_pct_in: f32,
    pub stun_timer: f32,
    pub silence_timer: f32,
    pub blocking: bool,
    #[allow(dead_code)]
    pub block_auras: bool,
    // флаги карт блока
    pub b_frost: bool,
    pub b_heal: bool,
    pub b_bombs: bool,
    pub b_echo: bool,
    pub b_emp: bool,
    pub b_implode: bool,
    pub b_overpower: bool,
    pub b_radar: bool,
    pub b_charge: bool,
    pub b_shock: bool,
    pub b_silence: bool,
    pub b_static: bool,
    pub b_saw: bool,
    pub b_supernova: bool,
    pub b_tactical: bool,
    pub b_teleport: bool,
}

impl Player {
    pub fn new(pos: Vec3, yaw: f32) -> Self {
        Player {
            pos,
            vel: Vec3::ZERO,
            yaw,
            pitch: 0.0,
            grounded: false,
            hp: 100.0,
            max_hp: 100.0,
            temp_hp: 0.0,
            temp_hp_timer: 0.0,
            alive: true,
            inactive: false,
            score: 0,
            move_mult: 1.0,
            jump_mult: 1.0,
            dmg_mult: 1.0,
            cd_mult: 1.0,
            shots_add: 0,
            spread_add: 0.0,
            bullet_speed_mult: 1.0,
            bullet_radius_mult: 1.0,
            hp_cost_per_shot: 0.0,
            no_cd: false,
            dist_dmg_growth: 0.0,
            armor_pct: 0.0,
            pristine: false,
            decay: false,
            thorns_pct: 0.0,
            phoenix: 0,
            lifesteal_flat: 0.0,
            leech_pct: 0.0,
            poison_dps: 0.0,
            poison_dur: 0.0,
            slow_pct: 0.0,
            slow_dur: 0.0,
            stun_dur: 0.0,
            knockback: 0.0,
            explosive_radius: 0.0,
            splash_dmg: 0.0,
            toxic_cloud: false,
            ricochet: 0,
            bounce_dmg_mult: 1.0,
            bounce_speed_keep: 1.0,
            pierce_platforms: false,
            homing: 0.0,
            regen: 0.0,
            aura_slow_pct: 0.0,
            aura_slow_radius: 0.0,
            drain_pct: 0.0,
            drain_radius: 0.0,
            temp_hp_on_hit: 0.0,
            temp_hp_dur: 0.0,
            speed_after_hit_mult: 1.0,
            speed_after_hit_timer: 0.0,
            speed_chasing_mult: 1.0,
            cd_reset_on_hit: false,
            cd_reset_chance: 0.0,
            speed_on_hit: false,
            empowered_idle: 0.0,
            idle_timer: 0.0,
            dot_amount: 0.0,
            dot_timer: 0.0,
            owned: Vec::new(),
            shockwave_on_kill: 0.0,
            shield_on_kill: 0.0,
            shield_hp: 0.0,
            fire_timer: 0.0,
            poison_timer: 0.0,
            poison_dps_in: 0.0,
            slow_timer: 0.0,
            slow_pct_in: 0.0,
            stun_timer: 0.0,
            silence_timer: 0.0,
            blocking: false,
            block_auras: false,
            b_frost: false,
            b_heal: false,
            b_bombs: false,
            b_echo: false,
            b_emp: false,
            b_implode: false,
            b_overpower: false,
            b_radar: false,
            b_charge: false,
            b_shock: false,
            b_silence: false,
            b_static: false,
            b_saw: false,
            b_supernova: false,
            b_tactical: false,
            b_teleport: false,
        }
    }

    pub fn look_dir(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(cp * sy, sp, -cp * cy)
    }

    pub fn eye(&self) -> Vec3 {
        self.pos + Vec3::new(0.0, EYE_HEIGHT, 0.0)
    }

    /// Эффективная скорость движения с учётом всех модификаторов
    pub fn move_speed(&self, base: f32, run: bool, toward_target: Option<Vec3>, my_pos: Vec3) -> f32 {
        let mut s = base * self.move_mult;
        if run {
            s *= 1.65;
        }
        if self.speed_after_hit_timer > 0.0 {
            s *= self.speed_after_hit_mult;
        }
        if self.slow_timer > 0.0 {
            s *= 1.0 - self.slow_pct_in;
        }
        if self.blocking {
            s *= 0.6;
        }
        if let Some(t) = toward_target {
            if self.speed_chasing_mult > 1.0 {
                let to_t = (t - my_pos).normalize_or_zero();
                let dir = Vec3::new(self.yaw.sin(), 0.0, -self.yaw.cos());
                if dir.dot(to_t) > 0.5 {
                    s *= self.speed_chasing_mult;
                }
            }
        }
        s
    }

    pub fn fire_cd(&self) -> f32 {
        if self.no_cd {
            0.0
        } else {
            (0.28 * self.cd_mult).max(0.03)
        }
    }

    #[allow(dead_code)]
    pub fn total_hp(&self) -> f32 {
        self.hp + self.temp_hp + self.shield_hp
    }
}

// ============================ Враги (SP) ============================

pub struct Enemy {
    pub pos: Vec3,
    pub base: Vec3,
    pub axis: Vec3,
    pub amp: f32,
    pub speed: f32,
    pub phase: f32,
    pub t: f32,
    pub hp: f32,
    pub fire_timer: f32,
    pub fire_cd: f32,
    pub hit_flash: f32,
    pub color: Color,
    pub poison_timer: f32,
    pub poison_dps: f32,
    pub slow_timer: f32,
    pub stun_timer: f32,
    pub silence_timer: f32,
}

// ============================ Пули ============================

pub struct Bullet {
    pub id: u32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub radius: f32,
    pub damage: f32,
    pub life: f32,
    pub from_player: u8, // индекс стрелявшего (0/1) или 255 для врагов
    pub dead: bool,
    // эффекты
    pub ricochet_left: i32,
    #[allow(dead_code)]
    pub pierce_left: i32,
    pub explosive: bool,
    pub homing: f32,
    pub bounce_dmg_mult: f32,
    pub bounce_speed_keep: f32,
    pub pierce_platforms: bool,
    pub dist_traveled: f32,
    pub dist_dmg_growth: f32,
    pub owner_idx: u8,
}

// ============================ Сущности (облака, бомбы, пилы, волны) ============================

#[derive(Clone, Copy, PartialEq)]
pub enum EntityKind {
    Cloud,     // токсичное облако
    Bomb,      // падающая бомба
    Saw,       // вращающаяся пила вокруг владельца
    Shockwave, // расширяющееся кольцо
    Supernova, // притяжение + оглушение
}

pub struct Entity {
    pub kind: EntityKind,
    pub pos: Vec3,
    pub vel: Vec3,
    pub t: f32,
    pub dur: f32,
    pub radius: f32,
    pub dmg: f32,
    pub owner: u8, // кто создал (наносит урон врагам/другому игроку)
    pub tick_timer: f32,
}

// ============================ Эффекты (визуал) ============================

pub struct Effect {
    pub pos: Vec3,
    pub t: f32,
    pub dur: f32,
    pub max_radius: f32,
    pub color: Color,
}

// ============================ Карты ============================

#[derive(Clone, Copy)]
pub struct Card {
    pub title: &'static str,
    pub desc: &'static str,
    pub apply: fn(&mut Player),
}

macro_rules! card {
    ($t:expr, $d:expr, $a:expr) => {
        Card {
            title: $t,
            desc: $d,
            apply: $a,
        }
    };
}

pub fn all_cards() -> Vec<Card> {
    vec![
        // === Наши базовые ===
        card!("Скорострельность", "Холод между выстрелами −12%", |p| p.cd_mult *= 0.88),
        card!("Урон", "+30% к урону", |p| p.dmg_mult *= 1.30),
        card!("Мультивыстрел", "+1 пуля за выстрел", |p| p.shots_add += 1),
        card!("Скорость", "+12% к скорости", |p| p.move_mult *= 1.12),
        card!("Прыгучесть", "+12% к силе прыжка", |p| p.jump_mult *= 1.12),
        card!("Броня", "+25 макс. HP, полное лечение", |p| {
            p.max_hp += 25.0;
            p.hp = p.max_hp;
        }),
        card!("Регенерация", "+2 HP в секунду", |p| p.regen += 2.0),
        card!("Крупный калибр", "+40% к размеру пуль", |p| p.bullet_radius_mult *= 1.40),
        card!("Вампиризм", "+3 HP за убийство", |p| p.lifesteal_flat += 3.0),
        // === Bullet Cards (Rounds) ===
        card!("Большая пуля", "Хитбокс пуль ×2, холод +15%", |p| {
            p.bullet_radius_mult *= 2.0;
            p.cd_mult *= 1.15;
        }),
        card!("Очередь", "+2 пули, −60% урона, холод +15%", |p| {
            p.shots_add += 2;
            p.dmg_mult *= 0.4;
            p.cd_mult *= 1.15;
        }),
        card!("Холодные пули", "Замедляют цель на 70%", |p| {
            p.slow_pct = 0.7;
            p.slow_dur = 2.0;
            p.cd_mult *= 1.15;
        }),
        card!("Комбайн", "+100% урона, холод +30%", |p| {
            p.dmg_mult *= 2.0;
            p.cd_mult *= 1.3;
        }),
        card!("Ослепление", "Оглушает цель при попадании", |p| {
            p.stun_dur = 1.0;
            p.cd_mult *= 1.15;
        }),
        card!("Фастбол", "Скорость пуль ×3.5, холод +60%", |p| {
            p.bullet_speed_mult *= 3.5;
            p.cd_mult *= 1.6;
        }),
        card!("Быстрая перемотка", "Скорость пуль ×2, холод −20%", |p| {
            p.bullet_speed_mult *= 2.0;
            p.cd_mult *= 0.8;
        }),
        card!("Яд", "Яд на 3с, +60% урона", |p| {
            p.poison_dps = 6.0;
            p.poison_dur = 3.0;
            p.dmg_mult *= 1.6;
            p.cd_mult *= 1.15;
        }),
        card!("Быстрый выстрел", "Скорость пуль ×2.5", |p| {
            p.bullet_speed_mult *= 2.5;
            p.cd_mult *= 1.15;
        }),
        card!("Твёрдая рука", "+40% HP, скорость пуль ×2", |p| {
            p.max_hp *= 1.4;
            p.hp = p.max_hp;
            p.bullet_speed_mult *= 2.0;
            p.cd_mult *= 1.15;
        }),
        card!("Замедленный детонатор", "Взрыв при попадании, −15% урона", |p| {
            p.explosive_radius = 2.5;
            p.splash_dmg = 15.0;
            p.dmg_mult *= 0.85;
            p.cd_mult *= 1.15;
        }),
        card!("Разбег", "+60% урона, скорость пуль ×2, холод ×2", |p| {
            p.dmg_mult *= 1.6;
            p.bullet_speed_mult *= 2.0;
            p.cd_mult *= 2.0;
        }),
        card!("Шквал", "+4 пули, −70% урона", |p| {
            p.shots_add += 4;
            p.dmg_mult *= 0.3;
        }),
        card!("Дробовик", "+3 пули, −55% урона, разброс", |p| {
            p.shots_add += 3;
            p.dmg_mult *= 0.45;
            p.spread_add += 0.06;
        }),
        card!("Точный расчёт", "+100% урона, холод ×2.5", |p| {
            p.dmg_mult *= 2.0;
            p.cd_mult *= 2.5;
        }),
        card!("Взрывные пули", "Взрыв при попадании", |p| {
            p.explosive_radius = 3.0;
            p.splash_dmg = 20.0;
            p.cd_mult *= 1.5;
        }),
        card!("Рост", "Урон растёт с дистанцией", |p| p.dist_dmg_growth += 0.04),
        card!("Беспорядок", "+5 рикошетов, −15% урона", |p| {
            p.ricochet += 5;
            p.dmg_mult *= 0.85;
        }),
        card!("Паразит", "Яд 5с, +50% вампиризм, +30% HP", |p| {
            p.poison_dps = 4.0;
            p.poison_dur = 5.0;
            p.leech_pct += 0.5;
            p.max_hp *= 1.3;
            p.hp = p.max_hp;
        }),
        card!("Рикошет", "+2 отскока, пули теряют половину скорости", |p| {
            p.ricochet += 2;
            p.bounce_speed_keep = 0.5;
            p.cd_mult *= 1.15;
        }),
        card!("Спрей", "Скорострельность ×10, −75% урона, разброс", |p| {
            p.cd_mult *= 0.1;
            p.dmg_mult *= 0.25;
            p.spread_add += 0.08;
        }),
        card!("Демонический договор", "Выстрел стоит 3 HP, без холода, +2 пули", |p| {
            p.no_cd = true;
            p.hp_cost_per_shot = 3.0;
            p.shots_add += 2;
            p.explosive_radius = 1.5;
            p.splash_dmg = 8.0;
        }),
        card!("Бронебойные", "Пули прошивают стены", |p| p.pierce_platforms = true),
        card!("Дистанционное управление", "Самонаводящиеся пули, скорость ×0.6", |p| {
            p.homing = 1.0;
            p.bullet_speed_mult *= 0.6;
            p.cd_mult *= 1.15;
        }),
        card!("Токсичное облако", "Облако яда при попадании", |p| {
            p.toxic_cloud = true;
            p.dmg_mult *= 0.75;
            p.cd_mult *= 1.2;
        }),
        card!("Шутник", "+2 рикошета, урон ×1.8 за отскок", |p| {
            p.ricochet += 2;
            p.bounce_dmg_mult = 1.8;
            p.dmg_mult *= 0.8;
            p.cd_mult *= 1.2;
        }),
        card!("Таран", "Отталкивает цель при попадании", |p| p.knockback += 8.0),
        // === Passive Utilities (Rounds) ===
        card!("Гигант", "+80% макс. HP", |p| {
            p.max_hp *= 1.8;
            p.hp = p.max_hp;
        }),
        card!("Пиявка", "75% урона вампиризм, +30% HP", |p| {
            p.leech_pct += 0.75;
            p.max_hp *= 1.3;
            p.hp = p.max_hp;
        }),
        card!("Танк", "+100% HP, холод +25%", |p| {
            p.max_hp *= 2.0;
            p.hp = p.max_hp;
            p.cd_mult *= 1.25;
        }),
        card!("Распад", "Урон по вам растягивается на 4с", |p| p.decay = true),
        card!("Защитник", "+30% HP, −20% урона", |p| {
            p.max_hp *= 1.3;
            p.hp = p.max_hp;
            p.armor_pct += 0.2;
        }),
        card!("Стеклянная пушка", "+100% урона, −75% HP", |p| {
            p.dmg_mult *= 2.0;
            p.max_hp *= 0.25;
            p.hp = p.max_hp;
        }),
        card!("Быстрая перезарядка", "Холод −70%", |p| p.cd_mult *= 0.3),
        card!("Sneaky", "Пули слегка наводятся на цель", |p| p.homing += 0.3),
        card!("Незапятнанное упорство", "−40% урона при HP > 90%", |p| p.pristine = true),
        // === Active Utilities (Rounds) ===
        card!("Драчун", "+50 временных HP на 3с после попадания", |p| {
            p.temp_hp_on_hit = 50.0;
            p.temp_hp_dur = 3.0;
        }),
        card!("Погоня", "+60% скорости при движении к цели", |p| p.speed_chasing_mult = 1.6),
        card!("Мусорщик", "Попадание сбрасывает холод", |p| p.cd_reset_on_hit = true),
        card!("Ледяное присутствие", "Замедляет врагов рядом", |p| {
            p.aura_slow_pct = 0.4;
            p.aura_slow_radius = 6.0;
            p.max_hp *= 1.25;
            p.hp = p.max_hp;
        }),
        card!("Воодушевление", "После 1.5с без выстрелов следующий ×2 урона", |p| {
            p.empowered_idle = 1.5;
            p.cd_mult *= 1.1;
        }),
        card!("Пожиратель жизни", "Высасывает HP рядом стоящих врагов", |p| {
            p.drain_pct = 0.05;
            p.drain_radius = 5.0;
            p.max_hp *= 1.25;
            p.hp = p.max_hp;
        }),
        card!("Феникс", "Воскрешение при смерти (1 раз)", |p| p.phoenix += 1),
        card!("Сияние", "Ударная волна при убийстве", |p| p.shockwave_on_kill = 15.0),
        card!("Щиты подняты", "+30 щита при убийстве", |p| p.shield_on_kill += 30.0),
        card!("Вкус крови", "+50% скорости на 3с после попадания", |p| {
            p.speed_after_hit_mult = 1.5;
            p.speed_on_hit = true;
        }),
        card!("Шипы", "Возвращает 30% полученного урона", |p| p.thorns_pct += 0.3),
        // === Block Cards (Rounds) — требуют блока (ПКМ) ===
        card!("Морозный удар", "Блок: замедляет врагов рядом", |p| {
            p.b_frost = true;
            p.max_hp *= 1.3;
            p.hp = p.max_hp;
        }),
        card!("Лечащее поле", "Блок: лечит вас", |p| {
            p.b_heal = true;
            p.max_hp *= 1.3;
            p.hp = p.max_hp;
        }),
        card!("Бомбы", "Блок: сбрасывает бомбы вниз", |p| {
            p.b_bombs = true;
            p.max_hp *= 1.3;
            p.hp = p.max_hp;
        }),
        card!("Эхо", "Блок: +10 временных HP при активации", |p| {
            p.b_echo = true;
            p.max_hp *= 1.1;
        }),
        card!("ИМП", "Блок: замедляет противника", |p| {
            p.b_emp = true;
            p.max_hp *= 1.3;
            p.hp = p.max_hp;
        }),
        card!("Имплозия", "Блок: притягивает врагов", |p| {
            p.b_implode = true;
            p.max_hp *= 1.5;
            p.hp = p.max_hp;
        }),
        card!("Превосходство", "Блок: 15% макс. HP урона рядом", |p| {
            p.b_overpower = true;
            p.max_hp *= 1.3;
            p.hp = p.max_hp;
        }),
        card!("Радарный выстрел", "Блок: автострельба по ближайшему", |p| {
            p.b_radar = true;
            p.max_hp *= 1.3;
            p.hp = p.max_hp;
        }),
        card!("Рывок щита", "Блок: толчок вперёд", |p| p.b_charge = true),
        card!("Ударная волна", "Блок: отталкивает врагов", |p| {
            p.b_shock = true;
            p.max_hp *= 1.5;
            p.hp = p.max_hp;
        }),
        card!("Тишина", "Блок: глушит врагов рядом", |p| {
            p.b_silence = true;
            p.max_hp *= 1.25;
            p.hp = p.max_hp;
        }),
        card!("Статическое поле", "Блок: замедляет и ранит", |p| p.b_static = true),
        card!("Пила", "Блок: пила вокруг вас на 2с", |p| {
            p.b_saw = true;
            p.max_hp *= 1.3;
            p.hp = p.max_hp;
        }),
        card!("Сверхновая", "Блок: притягивает и оглушает при выходе", |p| {
            p.b_supernova = true;
            p.max_hp *= 1.5;
            p.hp = p.max_hp;
        }),
        card!("Тактическая перезарядка", "Блок: сбрасывает холод", |p| p.b_tactical = true),
        card!("Телепорт", "Блок: телепорт вперёд", |p| p.b_teleport = true),
    ]
}

pub fn roll_offers(cards: &[Card], count: usize) -> Vec<usize> {
    let mut pool: Vec<usize> = (0..cards.len()).collect();
    let mut offers = Vec::new();
    for _ in 0..count.min(pool.len()) {
        let i = rand::gen_range(0, pool.len());
        offers.push(pool.remove(i));
    }
    offers
}