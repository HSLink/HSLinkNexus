use super::VOLUME_NAME;
use std::path::Path;

pub fn find_bl() -> Option<String> {
    let path = format!("/Volumes/{VOLUME_NAME}");
    Path::new(&path).is_dir().then_some(path)
}
