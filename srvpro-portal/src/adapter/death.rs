use crate::adapter::roomlist::RoomAction;

#[distributed_slice(crate::adapter::roomlist::ROOM_ACTIONS)]
static ACTION: RoomAction = RoomAction { plugin: srvpro::plugin::death::NAME, order: 10, export: "Death" };
