//! The fakes of the conformance suite's world over the stores that flume
//! host opens: the store of a drive and the computer's own, in folders of
//! the test's own. The world's places are decided and written as flume host
//! decides and writes them, and the stores hold each event to its form.

use flume::profiles::{drive_store, host_store, OpenDrive};
use flume::resident::Opened;
use flume_conformance::engine::world::World;
use flume_core::{Engine, HeldStates};
use flume_seams::LOCAL_DRIVE;
use std::sync::Arc;
use weir_resident::kit::Kit;
use weir_resident::store::Folders;

pub struct RealStores {
    folders: Folders,
    pub world: World,
    pub drive: Arc<OpenDrive>,
    pub host: Arc<OpenDrive>,
    pub opened: Arc<Opened>,
    /// The memory of the places, as flume host keeps it while it runs.
    pub states: Arc<HeldStates>,
}

impl RealStores {
    pub async fn open(kit: &Kit) -> RealStores {
        let folders = Folders {
            data: kit.data().to_path_buf(),
            state: kit.state().to_path_buf(),
        };
        let states = Arc::new(HeldStates::default());
        let opened = Arc::new(Opened::default());
        let drive = opens(kit, &folders, &states, &opened, LOCAL_DRIVE).await;
        let host = host_store(&folders, kit.tasks(), states.live_secrets()).await;
        let host = Arc::new(host.expect("the computer's own store"));
        opened.fill_host(host.clone());
        RealStores {
            folders,
            world: World::new(),
            drive,
            host,
            opened,
            states,
        }
    }

    /// The store of the drive `drive`, open beside the others.
    pub async fn of_drive(&self, kit: &Kit, drive: &str) -> Arc<OpenDrive> {
        opens(kit, &self.folders, &self.states, &self.opened, drive).await
    }

    /// An engine over the stores, as flume host builds one.
    pub fn engine(&self) -> Engine {
        self.over(self.states.clone())
    }

    /// An engine that remembers nothing, as after a restart of flume host:
    /// it builds each place from its events alone.
    pub fn restarted(&self) -> Engine {
        self.over(Arc::default())
    }

    fn over(&self, states: Arc<HeldStates>) -> Engine {
        let engine = self.world.engine().with_drives(self.opened.clone());
        engine.with_held_states(states)
    }
}

/// The store of the drive `drive`, opened in `folders` as flume host opens it,
/// among those of `opened`.
async fn opens(
    kit: &Kit,
    folders: &Folders,
    states: &HeldStates,
    opened: &Opened,
    drive: &str,
) -> Arc<OpenDrive> {
    let store = drive_store(folders, drive, None, kit.tasks(), states.live_secrets()).await;
    let store = Arc::new(store.expect("the drive's store"));
    opened.fill(drive, Ok(store.clone()));
    store
}
