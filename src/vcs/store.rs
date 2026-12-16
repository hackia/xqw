use std::fs;
use std::path::Path;

use jinshu::node::TrieNode;
use jinshu::storage::BlockDevice;
use noun::Noun;

use crate::vcs::XQW_DIR;
use crate::vcs::init::FileDevice;

/// Reads a Noun from the specified file path.
///
/// # Arguments
///
/// * `path` - The path to the file containing the serialized Noun.
///
/// # Returns
///
/// An `Option<Noun>` containing the deserialized Noun if successful, or `None` if reading or deserialization fails.
/// # Example
///
/// ```no_run
/// use crate::vcs::store::read_noun;
/// use std::path::Path;
///
/// let noun = read_noun(Path::new("path/to/file"));
/// ```
pub fn read_noun(path: &Path) -> Option<Noun> {
    let bytes = fs::read(path).ok()?;
    Noun::from_bytes(&bytes)
}
/// Reads the index from the specified file path.
///
/// # Arguments
///
/// * `path` - The path to the file containing the serialized index.
///
/// # Returns
///
/// An `Option<Vec<(Noun, u64)>>` containing the deserialized index entries if successful, or `None` if reading or deserialization fails.
/// # Example
///
/// ```no_run
/// use crate::vcs::store::read_index;
/// use std::path::Path;
///
/// let index = read_index(Path::new("path/to/index"));
/// ```
pub fn read_index(path: &Path) -> Option<Vec<(Noun, u64)>> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() % 40 != 0 {
        return None;
    }
    let mut entries = Vec::new();
    for chunk in bytes.chunks(40) {
        let noun = Noun::from_bytes(&chunk[..32])?;
        let lba = u64::from_le_bytes(chunk[32..40].try_into().ok()?);
        entries.push((noun, lba));
    }
    Some(entries)
}

/// Looks up the LBA for the given Noun in the index.
///
/// # Arguments
///
/// * `index` - The index to search.
/// * `noun` - The Noun to look up.
///
/// # Returns
///
/// An `Option<u64>` containing the LBA if found, or `None` if not found.
/// # Example
///
/// ```no_run
/// use crate::vcs::store::lookup;
/// use noun::Noun;
///
/// let index = vec![];
/// let noun = Noun::from_bytes(&[0u8; 32]).unwrap();
/// let lba = lookup(&index, &noun);
/// ```
pub fn lookup(index: &[(Noun, u64)], noun: &Noun) -> Option<u64> {
    index.iter().find(|(n, _)| n == noun).map(|(_, lba)| *lba)
}

/// Loads a page from the specified LBA.
///
/// # Arguments
///
/// * `lba` - The LBA of the page to load.
///
/// # Returns
///
/// An `Option<TrieNode>` containing the loaded page if successful, or `None` if the page does not exist.
/// # Example
///
/// ```no_run
/// use crate::vcs::store::load_page;
///
/// let page = load_page(0);
/// ```
pub fn load_page(lba: u64) -> Option<TrieNode> {
    let path = format!("{XQW_DIR}/pages/{lba}");
    if !Path::new(&path).exists() {
        return None;
    }
    let mut node = TrieNode::new();
    FileDevice.read_node(lba, &mut node as *mut TrieNode as u64);
    Some(node)
}

/// Converts a Noun to its hexadecimal string representation.
///
/// # Arguments
///
/// * `noun` - The Noun to convert.
///
/// # Returns
///
/// A `String` containing the hexadecimal representation of the Noun.
/// # Example
///
/// ```no_run
/// use crate::vcs::store::hex;
/// use noun::Noun;
///
/// let noun = Noun::from_bytes(&[0u8; 32]).unwrap();
/// let hex_str = hex(&noun);
/// ```
pub fn hex(noun: &Noun) -> String {
    noun.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

/// Returns the file path for the given Noun object within the specified root directory.
///
/// # Arguments
///
/// * `root` - The root directory containing the objects.
/// * `noun` - The Noun object to get the path for.
///
/// # Returns
///
/// A `std::path::PathBuf` representing the file path of the Noun object.
/// # Example
///
/// ```no_run
/// use crate::vcs::store::object_path;
/// use noun::Noun;
/// use std::path::Path;
///
/// let root = Path::new(".");
/// let noun = Noun::from_bytes(&[0u8; 32]).unwrap();
/// let path = object_path(root, &noun);
/// ```
pub fn object_path(root: &Path, noun: &Noun) -> std::path::PathBuf {
    root.join(format!("{XQW_DIR}/objects")).join(hex(noun))
}

/// Reads the object corresponding to the given Noun from the specified root directory.
///
/// # Arguments
///
/// * `root` - The root directory containing the objects.
/// * `noun` - The Noun object to read.
///
/// # Returns
///
/// An `Option<Vec<u8>>` containing the object's bytes if successful, or `None` if reading fails.
/// # Example
///
/// ```no_run
/// use crate::vcs::store::read_object;
/// use noun::Noun;
/// use std::path::Path;
///
/// let root = Path::new(".");
/// let noun = Noun::from_bytes(&[0u8; 32]).unwrap();
/// let bytes = read_object(root, &noun);
/// ```
pub fn read_object(root: &Path, noun: &Noun) -> Option<Vec<u8>> {
    fs::read(object_path(root, noun)).ok()
}
/// Writes the given bytes as an object corresponding to the specified Noun in the root directory.  
/// # Arguments
///
/// * `root` - The root directory containing the objects.
/// * `noun` - The Noun object to write.
/// * `bytes` - The bytes to write as the object.
///
/// # Returns
///
/// A `std::io::Result<()>` indicating success or failure.
/// # Example
///
/// ```no_run
/// use crate::vcs::store::write_object;
/// use noun::Noun;
/// use std::path::Path;
///
/// let root = Path::new(".");
/// let noun = Noun::from_bytes(&[0u8; 32]).unwrap();
/// let bytes = vec![0u8; 32];
/// write_object(root, &noun, &bytes).unwrap();
/// ```
pub fn write_object(root: &Path, noun: &Noun, bytes: &[u8]) -> std::io::Result<()> {
    let dir = root.join(format!("{XQW_DIR}/objects"));
    fs::create_dir_all(&dir)?;
    let path = dir.join(hex(noun));
    if !path.exists() {
        fs::write(path, bytes)?;
    }
    Ok(())
}

/// Reads the signature corresponding to the given Noun from the specified root directory.
///
/// # Arguments
///
/// * `root` - The root directory containing the objects.
/// * `noun` - The Noun object whose signature to read.
///
/// # Returns
///
/// An `Option<Vec<u8>>` containing the signature's bytes if successful, or `None` if reading fails.
/// # Example
///
/// ```no_run
/// use crate::vcs::store::read_signature;
/// use noun::Noun;
/// use std::path::Path;
///
/// let root = Path::new(".");
/// let noun = Noun::from_bytes(&[0u8; 32]).unwrap();
/// let signature = read_signature(root, &noun);
/// ```
pub fn read_signature(root: &Path, noun: &Noun) -> Option<Vec<u8>> {
    fs::read(
        root.join(format!("{XQW_DIR}/objects"))
            .join(format!("{}.sig", hex(noun))),
    )
    .ok()
}

pub fn write_signature(root: &Path, noun: &Noun, signature: &[u8]) -> std::io::Result<()> {
    let dir = root.join(format!("{XQW_DIR}/objects"));
    fs::create_dir_all(&dir)?;
    fs::write(dir.join(format!("{}.sig", hex(noun))), signature)
}
