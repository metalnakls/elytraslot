//! The server owns the stack. No client request contains an item or damage.
pub const CHANNEL: &str = "mcr:elytra_v1";
pub const HELLO: u8 = 0;
const STATE: u8 = 1;
const CLICK: u8 = 2;
pub const MASK: u32 = i32::MAX as u32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct State {
    pub revision: u32,
    pub equipped: bool,
    pub damage: u32,
    pub maximum: u32,
}

fn varint(bytes: &mut &[u8]) -> Option<u32> {
    let mut acc = 0;
    for i in 0..5 {
        let (&b, rest) = bytes.split_first()?;
        *bytes = rest;
        if i == 4 && b > 7 {
            return None;
        }
        acc |= u32::from(b & 127) << (i * 7);
        if b < 128 {
            return (i == 0 || b != 0).then_some(acc);
        }
    }
    None
}
fn emit(out: &mut Vec<u8>, mut n: u32) {
    while n >= 128 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}
impl State {
    pub fn ready(self) -> bool {
        self.equipped && self.damage < self.maximum.saturating_sub(1)
    }
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let mut b = bytes.strip_prefix(&[STATE])?;
        let revision = varint(&mut b)?;
        let (&flag, rest) = b.split_first()?;
        b = rest;
        let damage = varint(&mut b)?;
        let maximum = varint(&mut b)?;
        if !b.is_empty()
            || flag > 1
            || (flag == 0 && (damage != 0 || maximum != 0))
            || (flag == 1 && (maximum == 0 || damage > maximum))
        {
            return None;
        }
        Some(Self {
            revision,
            equipped: flag == 1,
            damage,
            maximum,
        })
    }
    pub fn encode(self) -> Vec<u8> {
        let mut bytes = vec![STATE];
        emit(&mut bytes, self.revision);
        bytes.push(u8::from(self.equipped));
        emit(&mut bytes, self.damage);
        emit(&mut bytes, self.maximum);
        bytes
    }
    pub fn click(self) -> Vec<u8> {
        let mut bytes = vec![CLICK];
        emit(&mut bytes, self.revision);
        bytes
    }
}
pub fn clicked(data: &[u8]) -> Option<u32> {
    let mut bytes = data.strip_prefix(&[CLICK])?;
    let r = varint(&mut bytes)?;
    bytes.is_empty().then_some(r)
}
pub fn advertised(data: &[u8]) -> bool {
    data.split(|b| *b == 0).any(|c| c == CHANNEL.as_bytes())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fabric_frames_and_invalid_requests() {
        for rev in [0, 127, 128, 16384, MASK] {
            let state = State {
                revision: rev,
                equipped: true,
                damage: 430,
                maximum: 432,
            };
            assert_eq!(State::parse(&state.encode()), Some(state));
            assert_eq!(clicked(&state.click()), Some(rev));
            assert!(state.ready());
            assert!(
                !State {
                    damage: 431,
                    ..state
                }
                .ready()
            );
        }
        for invalid in [
            &[2, 128, 0][..],
            &[2, 1, 2],
            &[2, 255, 255, 255, 255, 8],
            &[0],
            &[2],
        ] {
            assert_eq!(clicked(invalid), None);
        }
        assert!(State::parse(&[1, 0, 0, 0, 1]).is_none());
        assert!(State::parse(&[1, 0, 1, 0, 0]).is_none());
        assert!(State::parse(&[1, 0, 2, 0, 1]).is_none());
        assert!(State::parse(&[1, 0, 1, 3, 2]).is_none());
    }
}
