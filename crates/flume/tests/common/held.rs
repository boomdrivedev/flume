//! A place as flume's stores hold it, built from its events as flume host
//! builds it.

use flume::profiles::store::state_dir::StateDir;
use flume::served::{socket_from, SocketDrives};
use flume_core::Joined;
use flume_seams::{DriveStores, HeldState, PlaceId};
use std::path::Path;
use std::sync::Arc;

/// The place `place` as the stores of `drives` hold it, its texts under
/// flume's state folder `state`, and none where no store holds it.
pub fn held_in(state: &Path, drives: Arc<dyn DriveStores>, place: &str) -> Option<HeldState> {
    let joined = Joined::new(
        Arc::new(StateDir::at(state)),
        drives,
        Arc::new(|_, _| None),
        Arc::new(|| (0, "a test".into(), None)),
    );
    let read = joined
        .read_or_why(&PlaceId::new(place))
        .unwrap_or_else(|why| panic!("{place} cannot be read: {why}"));
    read.map(|read| read.state.into_owned())
}

/// flume's stores as a command reaches them, through the socket of the
/// flume host whose state is under `state_home` and whose socket's folder
/// is `user`.
pub fn stores_of(state_home: &Path, user: &Path) -> Arc<dyn DriveStores> {
    let socket = socket_from(|name| match name {
        "XDG_STATE_HOME" => Some(state_home.as_os_str().to_os_string()),
        super::resident::USER_SCRATCH => Some(user.as_os_str().to_os_string()),
        _ => None,
    });
    Arc::new(SocketDrives::new(socket))
}
