fn wings_request(
    game: &mut crate::game::Game<'_>,
    conn: u32,
    packet: &horizon_protocol::packets::play::Serverbound,
) -> core::ops::ControlFlow<()> {
    use core::ops::ControlFlow::*;
    if crate::game::wings::receive(game, conn, packet) {
        Break(())
    } else {
        Continue(())
    }
}
