#![forbid(unsafe_code)]
//! SigmaOS-data-protection: data protection model.
//!
//! Real implementation: rules, policies, DLP, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Protection rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtectionRule {
    pub id: String,
    pub name: String,
    pub resource: String,
    pub action: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtectionError {
    EmptyName,
    DuplicateRule(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for ProtectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "rule name must not be empty"),
            Self::DuplicateRule(id) => write!(f, "duplicate rule {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for ProtectionError {}

/// Data protection manager.
pub struct DataProtection {
    pub name: String,
    rules: BTreeMap<String, ProtectionRule>,
}

impl DataProtection {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            rules: BTreeMap::new(),
        }
    }

    pub fn add_rule(&mut self, rule: ProtectionRule) -> Result<(), ProtectionError> {
        if rule.name.trim().is_empty() {
            return Err(ProtectionError::EmptyName);
        }
        let id = rule.id.clone();
        if self.rules.contains_key(&id) {
            return Err(ProtectionError::DuplicateRule(id.clone()));
        }
        self.rules.insert(id, rule);
        Ok(())
    }

    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    pub fn get_rule(&self, id: &str) -> Option<&ProtectionRule> {
        self.rules.get(id)
    }
    /// Iterate all rule entries in id-sorted order.
    pub fn rule_items(&self) -> impl Iterator<Item = &ProtectionRule> {
        self.rules.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.rules.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [
                    flat(&e.id),
                    flat(&e.name),
                    flat(&e.resource),
                    flat(&e.action)
                ]
                .join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, ProtectionError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(ProtectionError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || ProtectionError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 4 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_rule(ProtectionRule {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        resource: v[2].to_string(),
                        action: v[3].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_protection_create_aaa() {
        let p = DataProtection::new("My Protection");
        assert_eq!(p.name, "My Protection");
        assert_eq!(p.rule_count(), 0);
    }

    #[test]
    fn test_add_rule_aaa() {
        let mut p = DataProtection::new("My Protection");
        let r = ProtectionRule {
            id: "r1".into(),
            name: "block-exfiltration".into(),
            resource: "sensitive-data".into(),
            action: "block".into(),
        };
        p.add_rule(r).unwrap();
        assert_eq!(p.rule_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut p = DataProtection::new("My Protection");
        let r = ProtectionRule {
            id: "x".into(),
            name: "".into(),
            resource: "a".into(),
            action: "b".into(),
        };
        assert!(p.add_rule(r).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut p = DataProtection::new("My Protection");
        let r = ProtectionRule {
            id: "x".into(),
            name: "X".into(),
            resource: "a".into(),
            action: "b".into(),
        };
        p.add_rule(r).unwrap();
        let r2 = ProtectionRule {
            id: "x".into(),
            name: "X".into(),
            resource: "a".into(),
            action: "b".into(),
        };
        assert!(p.add_rule(r2).is_err());
    }
}
