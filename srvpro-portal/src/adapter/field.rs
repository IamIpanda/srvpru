use crate::adapter::roomlist::RoomAction;

#[distributed_slice(crate::adapter::roomlist::ROOM_ACTIONS)]
static ACTION: RoomAction = RoomAction { plugin: srvpro::plugin::base::field::NAME, order: 0, export: "Field" };
