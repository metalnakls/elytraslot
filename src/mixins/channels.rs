fn wings_channels(channels: &mut Vec<String>) {
    if !horizon_client::mod_list::ModList::load(std::path::Path::new("."))
        .is_native_disabled("elytra_slot")
    {
        channels.push(elytra_slot::protocol::CHANNEL.to_owned());
    }
}
