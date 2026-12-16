use awq::AwqState;
use jinshu::{
    node::TrieNode,
    storage::{BlockDevice, StorageEngine},
};
use noun::Noun;
use std::fs;
use std::path::Path;

use crate::{
    vcs::XQW_DIR,
    vcs::utils::{info, ok},
};

/// A block device implementation that stores data in the file system under the `XQW_DIR` directory.
/// This implementation uses the `XQW_DIR` constant to determine the directory where the data is stored.
/// All data for the repository is stored under this directory, including `pages`, the `index`, and the `HEAD` file.
/// This ensures that all repository-related data is contained within a single directory, making it easier to manage and maintain.
/// # Example
///
/// ```no_run
/// use std::path::Path;
/// use crate::vcs::init::init_repository;
///
/// let path = Path::new(".");
/// init_repository(path);
/// ```
pub struct FileDevice;

impl BlockDevice for FileDevice {
    // Implement the required methods for the BlockDevice trait
    /// Writes a node to the storage device from the specified physical address.
    fn write_node(&self, lba: u64, data_phys_addr: u64) {
        let bytes = unsafe { std::slice::from_raw_parts(data_phys_addr as *const u8, 4096) };
        fs::create_dir_all(format!("{XQW_DIR}/pages")).unwrap();
        fs::write(format!("{XQW_DIR}/pages/{lba}"), bytes).unwrap();
    }
    /// Reads a node from the storage device into the specified physical address.
    fn read_node(&self, lba: u64, dest_phys_addr: u64) {
        let bytes = fs::read(format!("{XQW_DIR}/pages/{lba}")).unwrap();
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), dest_phys_addr as *mut u8, 4096);
        }
    }
}
/// Initializes a new repository at the specified path.
/// # Arguments
///
/// * `p` - The path where the repository should be initialized.
/// # Panics
///
/// This function will panic if it fails to create the necessary directories or write to the files.
/// # Example
///
/// ```no_run
/// use std::path::Path;
/// use crate::vcs::init::init_repository;
///
/// let path = Path::new(".");
/// init_repository(path);
/// ```
pub fn init_repository(p: &Path) {
    if p.join(XQW_DIR).exists() {
        ok("Repository already initialized");
        return;
    }
    let device = FileDevice;
    let node = TrieNode::new();
    let root = Noun::of(&node.calculate_noun());
    let mut engine = StorageEngine::new(1024, &device);
    let lba = engine
        .persist_node(&node as *const TrieNode as u64)
        .expect("disk full");
    fs::write(
        p.join(XQW_DIR).join("index"),
        [root.as_ref(), &lba.to_le_bytes()].concat(),
    )
    .expect("failed to write index");
    let state = AwqState::new(&root);
    fs::write(
        p.join(XQW_DIR).join("HEAD"),
        state.get_active_root().as_ref(),
    )
    .expect("failed to write HEAD");
    let hex: String = root.as_ref().iter().map(|b| format!("{b:02x}")).collect();
    info("Repository initialized.", &hex);
}
