use std::cmp::Ordering;
use std::fmt;

use get_size2::GetSize;

#[derive(Debug, Clone, Eq, PartialEq, Hash, GetSize)]
pub struct StructVersion {
    pub major: i32,
    pub minor: i32,
    pub tag: Option<String>,
}

impl StructVersion {
    pub const fn new(major: i32, minor: i32, tag: Option<String>) -> Self {
        Self { major, minor, tag }
    }
}

impl Default for StructVersion {
    fn default() -> Self {
        Self {
            major: 24,
            minor: 1,
            tag: None,
        }
    }
}

impl fmt::Display for StructVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(tag) = &self.tag {
            write!(f, "{}.{}-{}", self.major, self.minor, tag)
        } else {
            write!(f, "{}.{}", self.major, self.minor)
        }
    }
}

impl PartialOrd for StructVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for StructVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.major.cmp(&other.major) {
            Ordering::Equal => match self.minor.cmp(&other.minor) {
                Ordering::Equal => Ordering::Equal,
                o => o,
            },
            o => o,
        }
    }
}

impl std::str::FromStr for StructVersion {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split('.');
        let major_str = parts.next().ok_or("missing major")?;
        let minor_tag = parts.next().ok_or("missing minor")?;

        if parts.next().is_some() {
            return Err("too many parts".into());
        }

        let major: i32 = major_str.parse().map_err(|_| "invalid major")?;
        let mut minor_tag_parts = minor_tag.splitn(2, '-');
        let minor_str = minor_tag_parts.next().unwrap();
        let minor: i32 = minor_str.parse().map_err(|_| "invalid minor")?;
        let tag = minor_tag_parts.next().map(|s| s.to_string());

        Ok(StructVersion::new(major, minor, tag))
    }
}

impl From<&str> for StructVersion {
    fn from(s: &str) -> Self {
        s.parse().expect("invalid version string")
    }
}
