use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};

pub const PORT: u16 = 47771;

// Типы сообщений
pub const MSG_DISCOVER: u8 = 0x01;
pub const MSG_DISCOVER_OK: u8 = 0x02;
pub const MSG_JOIN: u8 = 0x03;
pub const MSG_WELCOME: u8 = 0x04;
pub const MSG_INPUT: u8 = 0x10;
pub const MSG_SNAPSHOT: u8 = 0x20;
pub const MSG_BYE: u8 = 0x30;

#[derive(PartialEq, Clone, Copy)]
pub enum Role {
    Single,
    Host,
    Client,
}

/// Ввод клиента, передаваемый хосту
#[derive(Default, Clone, Copy)]
pub struct NetInput {
    pub keys: u32,
    pub yaw: f32,
    pub pitch: f32,
    pub pick: i8, // -1 = нет выбора
}

pub struct Net {
    pub role: Role,
    socket: UdpSocket,
    pub peer: Option<SocketAddr>,
    pub connected: bool,
    pub last_recv: f64,
    discover_timer: f64,
    join_timer: f64,
    /// Последний полученный снапшот (клиент)
    pub snapshot: Vec<u8>,
    /// Последний полученный ввод (хост)
    pub input: NetInput,
    // события текущего poll-а
    pub got_discover_ok: bool,
    pub got_welcome: bool,
    pub got_join: bool,
    pub got_bye: bool,
}

// ---------- сериализация ----------

fn push_f32(buf: &mut Vec<u8>, v: f32) {
    buf.extend_from_slice(&v.to_le_bytes());
}
fn push_u32(buf: &mut Vec<u8>, v: u32) {
    buf.extend_from_slice(&v.to_le_bytes());
}
fn push_u8(buf: &mut Vec<u8>, v: u8) {
    buf.push(v);
}
fn push_i8(buf: &mut Vec<u8>, v: i8) {
    buf.push(v as u8);
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.i + n > self.b.len() {
            self.i = self.b.len();
            None
        } else {
            let s = &self.b[self.i..self.i + n];
            self.i += n;
            Some(s)
        }
    }
    fn u8(&mut self) -> u8 {
        match self.take(1) {
            Some(s) => s[0],
            None => 0,
        }
    }
    fn i8(&mut self) -> i8 {
        self.u8() as i8
    }
    fn u32(&mut self) -> u32 {
        match self.take(4) {
            Some(s) => u32::from_le_bytes([s[0], s[1], s[2], s[3]]),
            None => 0,
        }
    }
    fn f32(&mut self) -> f32 {
        match self.take(4) {
            Some(s) => f32::from_le_bytes([s[0], s[1], s[2], s[3]]),
            None => 0.0,
        }
    }
}

impl Net {
    pub fn host() -> std::io::Result<Net> {
        let socket = UdpSocket::bind(("0.0.0.0", PORT))?;
        socket.set_nonblocking(true)?;
        Ok(Net {
            role: Role::Host,
            socket,
            peer: None,
            connected: false,
            last_recv: macroquad::time::get_time(),
            discover_timer: 0.0,
            join_timer: 0.0,
            snapshot: Vec::new(),
            input: NetInput::default(),
            got_discover_ok: false,
            got_welcome: false,
            got_join: false,
            got_bye: false,
        })
    }

    pub fn client(direct: Option<String>) -> std::io::Result<Net> {
        let socket = UdpSocket::bind(("0.0.0.0", 0))?;
        socket.set_nonblocking(true)?;
        socket.set_broadcast(true)?;
        let mut net = Net {
            role: Role::Client,
            socket,
            peer: None,
            connected: false,
            last_recv: macroquad::time::get_time(),
            discover_timer: 0.0,
            join_timer: 0.0,
            snapshot: Vec::new(),
            input: NetInput::default(),
            got_discover_ok: false,
            got_welcome: false,
            got_join: false,
            got_bye: false,
        };
        if let Some(ip) = direct {
            let addr = format!("{}:{}", ip, PORT);
            // сначала как IP, потом как доменное имя
            match addr.parse::<SocketAddr>() {
                Ok(sa) => net.peer = Some(sa),
                Err(_) => {
                    if let Ok(mut it) = addr.to_socket_addrs() {
                        net.peer = it.next();
                    }
                }
            }
        }
        Ok(net)
    }

    /// Обработка всех входящих пакетов (неблокирующий recv).
    pub fn poll(&mut self, now: f64) {
        self.got_discover_ok = false;
        self.got_welcome = false;
        self.got_join = false;
        self.got_bye = false;
        let mut buf = [0u8; 8192];
        loop {
            match self.socket.recv_from(&mut buf) {
                Ok((n, addr)) => {
                    if n < 1 {
                        continue;
                    }
                    let t = buf[0];
                    self.last_recv = now;
                    match t {
                        MSG_DISCOVER if self.role == Role::Host => {
                            let _ = self.socket.send_to(&[MSG_DISCOVER_OK], addr);
                        }
                        MSG_DISCOVER_OK if self.role == Role::Client => {
                            if self.peer.is_none() {
                                self.peer = Some(addr);
                            }
                            self.got_discover_ok = true;
                        }
                        MSG_JOIN if self.role == Role::Host => {
                            self.peer = Some(addr);
                            self.connected = true;
                            let _ = self.socket.send_to(&[MSG_WELCOME], addr);
                            self.got_join = true;
                        }
                        MSG_WELCOME if self.role == Role::Client => {
                            self.connected = true;
                            self.got_welcome = true;
                        }
                        MSG_INPUT if self.role == Role::Host && n >= 14 => {
                            let mut r = Reader { b: &buf, i: 1 };
                            self.input = NetInput {
                                keys: r.u32(),
                                yaw: r.f32(),
                                pitch: r.f32(),
                                pick: r.i8(),
                            };
                        }
                        MSG_SNAPSHOT if self.role == Role::Client => {
                            self.snapshot.clear();
                            self.snapshot.extend_from_slice(&buf[..n]);
                        }
                        MSG_BYE => {
                            self.connected = false;
                            self.peer = None;
                            self.got_bye = true;
                        }
                        _ => {}
                    }
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
    }

    /// Клиент: периодический DISCOVER / JOIN до установки соединения
    pub fn client_maintain(&mut self, now: f64) {
        if self.connected {
            return;
        }
        if self.peer.is_none() {
            if now - self.discover_timer > 0.5 {
                self.discover_timer = now;
                if let Ok(bcast) = format!("255.255.255.255:{}", PORT).parse::<SocketAddr>() {
                    let _ = self.socket.send_to(&[MSG_DISCOVER], bcast);
                }
            }
        } else if now - self.join_timer > 0.3 {
            self.join_timer = now;
            if let Some(addr) = self.peer {
                let _ = self.socket.send_to(&[MSG_JOIN], addr);
            }
        }
    }

    pub fn send_input(&self, input: &NetInput) {
        if let Some(addr) = self.peer {
            let mut buf = Vec::with_capacity(16);
            push_u8(&mut buf, MSG_INPUT);
            push_u32(&mut buf, input.keys);
            push_f32(&mut buf, input.yaw);
            push_f32(&mut buf, input.pitch);
            push_i8(&mut buf, input.pick);
            let _ = self.socket.send_to(&buf, addr);
        }
    }

    pub fn send_snapshot(&self, buf: &[u8]) {
        if let Some(addr) = self.peer {
            let _ = self.socket.send_to(buf, addr);
        }
    }

    pub fn send_bye(&mut self) {
        if let Some(addr) = self.peer {
            let _ = self.socket.send_to(&[MSG_BYE], addr);
        }
        self.connected = false;
        self.peer = None;
    }

    pub fn disconnected_timeout(&self, now: f64, timeout: f64) -> bool {
        self.connected && now - self.last_recv > timeout
    }
}

// ---------- сборка/чтение снапшота ----------

pub struct SnapshotBuilder {
    pub buf: Vec<u8>,
}

impl SnapshotBuilder {
    pub fn new() -> Self {
        SnapshotBuilder {
            buf: Vec::with_capacity(2048),
        }
    }
    pub fn u8(&mut self, v: u8) {
        push_u8(&mut self.buf, v);
    }
    pub fn i8(&mut self, v: i8) {
        push_i8(&mut self.buf, v);
    }
    pub fn u32(&mut self, v: u32) {
        push_u32(&mut self.buf, v);
    }
    pub fn f32(&mut self, v: f32) {
        push_f32(&mut self.buf, v);
    }
    pub fn vec3(&mut self, v: macroquad::prelude::Vec3) {
        push_f32(&mut self.buf, v.x);
        push_f32(&mut self.buf, v.y);
        push_f32(&mut self.buf, v.z);
    }
    pub fn color(&mut self, c: macroquad::prelude::Color) {
        push_u8(&mut self.buf, (c.r * 255.0) as u8);
        push_u8(&mut self.buf, (c.g * 255.0) as u8);
        push_u8(&mut self.buf, (c.b * 255.0) as u8);
        push_u8(&mut self.buf, (c.a * 255.0) as u8);
    }
    pub fn finish(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.buf)
    }
}

pub struct SnapshotReader<'a> {
    r: Reader<'a>,
}

impl<'a> SnapshotReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        SnapshotReader {
            r: Reader { b: buf, i: 1 },
        }
    }
    pub fn u8(&mut self) -> u8 {
        self.r.u8()
    }
    pub fn i8(&mut self) -> i8 {
        self.r.i8()
    }
    pub fn u32(&mut self) -> u32 {
        self.r.u32()
    }
    pub fn f32(&mut self) -> f32 {
        self.r.f32()
    }
    pub fn vec3(&mut self) -> macroquad::prelude::Vec3 {
        let x = self.r.f32();
        let y = self.r.f32();
        let z = self.r.f32();
        macroquad::prelude::Vec3::new(x, y, z)
    }
    pub fn color(&mut self) -> macroquad::prelude::Color {
        macroquad::prelude::Color::new(
            self.r.u8() as f32 / 255.0,
            self.r.u8() as f32 / 255.0,
            self.r.u8() as f32 / 255.0,
            self.r.u8() as f32 / 255.0,
        )
    }
}