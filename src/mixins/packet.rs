fn wings_packet(
    game: &crate::game::Game<'_>,
    packet: &horizon_protocol::packets::play::Clientbound,
) {
    crate::game::wings::packet(game, packet);
}
