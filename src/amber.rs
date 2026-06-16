use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

/// THE AMBER CHAMBER (Law III of the Token-Eco)
/// A semantic resonance cache. It does not store text; it stores cured convergences.
/// 
/// When a Semantic Atom is distilled and subsequently resolved (cured by the LLM or the human),
/// its cured state is *crystallized into Amber*. When the exact same structural divergence
/// occurs again, the Distiller does not bother the Oracle (the LLM). It queries the Amber.
/// If the Glyphic Signature resonates, the solution is retrieved instantly.
/// 
/// **Zero tokens. Zero latency. Infinite recall.**
pub struct AmberChamber {
    root: PathBuf,
}

impl AmberChamber {
    /// Creates a new Amber Chamber at the specified base directory.
    /// The chamber lives at `{base_dir}/.opencode_local/amber/`
    pub fn new(base_dir: &Path) -> Self {
        let root = base_dir.join(".opencode_local").join("amber");
        let _ = fs::create_dir_all(&root);
        Self { root }
    }

    /// Computes the Glyphic Signature.
    /// We hash the structural essence (Divergence + Locus + Bond), ignoring volatile noise.
    /// This signature is the key by which we seek resonance in the Amber.
    pub fn compute_signature(divergence: &str, locus: &str, bond_break: &str) -> u64 {
        let mut hasher = DefaultHasher::new();
        divergence.hash(&mut hasher);
        locus.hash(&mut hasher);
        bond_break.hash(&mut hasher);
        hasher.finish()
    }

    /// Seeks resonance in the Amber. If the exact semantic divergence has been cured before,
    /// it returns the cured state instantly. Zero LLM invocation.
    /// 
    /// # Returns
    /// - `Some(String)` - The cured state that was previously crystallized
    /// - `None` - No resonance found; the Oracle must be consulted
    pub fn seek_resonance(&self, signature: u64) -> Option<String> {
        let path = self.root.join(format!("{:x}.amber", signature));
        fs::read_to_string(path).ok()
    }

    /// Crystallizes a cured state into the Amber for future resonance.
    /// 
    /// # Arguments
    /// - `signature` - The Glyphic Signature of the divergence
    /// - `cured_state` - The resolved/cured state provided by the Oracle or human
    /// 
    /// # Note
    /// In the substrate, we do not panic on storage failure.
    /// We simply let the Oracle run next time.
    pub fn crystallize(&self, signature: u64, cured_state: &str) {
        let path = self.root.join(format!("{:x}.amber", signature));
        let _ = fs::write(path, cured_state);
    }

    /// Returns the path to the Amber Chamber root directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Clears all crystallized states from the Amber Chamber.
    /// Use with caution - this erases the accumulated memory of the substrate.
    pub fn clear(&self) -> std::io::Result<()> {
        if self.root.exists() {
            fs::remove_dir_all(&self.root)?;
            let _ = fs::create_dir_all(&self.root);
        }
        Ok(())
    }

    /// Returns the number of crystallized states currently stored.
    pub fn count(&self) -> usize {
        if !self.root.exists() {
            return 0;
        }
        fs::read_dir(&self.root)
            .map(|entries| entries.filter_map(|e| e.ok()).count())
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_crystallize_and_seek_resonance() {
        let temp_dir = env::temp_dir().join("amber_test_1");
        let _ = fs::remove_dir_all(&temp_dir);
        
        let chamber = AmberChamber::new(&temp_dir);
        
        let divergence = "mismatched types";
        let locus = "src/main.rs:42";
        let bond_break = "expected String";
        
        let signature = AmberChamber::compute_signature(divergence, locus, bond_break);
        let cured_state = "Use `.to_string()` to convert &str to String";
        
        // Initially, no resonance
        assert!(chamber.seek_resonance(signature).is_none());
        
        // Crystallize the cure
        chamber.crystallize(signature, cured_state);
        
        // Now resonance should be found
        let found = chamber.seek_resonance(signature);
        assert!(found.is_some());
        assert_eq!(found.unwrap(), cured_state);
        
        // Cleanup
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_different_signatures() {
        let temp_dir = env::temp_dir().join("amber_test_2");
        let _ = fs::remove_dir_all(&temp_dir);
        
        let chamber = AmberChamber::new(&temp_dir);
        
        let sig1 = AmberChamber::compute_signature("error A", "loc A", "bond A");
        let sig2 = AmberChamber::compute_signature("error B", "loc B", "bond B");
        
        assert_ne!(sig1, sig2, "Different divergences should produce different signatures");
        
        // Cleanup
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_count_and_clear() {
        let temp_dir = env::temp_dir().join("amber_test_3");
        let _ = fs::remove_dir_all(&temp_dir);
        
        let chamber = AmberChamber::new(&temp_dir);
        
        assert_eq!(chamber.count(), 0);
        
        chamber.crystallize(1, "cure 1");
        chamber.crystallize(2, "cure 2");
        chamber.crystallize(3, "cure 3");
        
        assert_eq!(chamber.count(), 3);
        
        chamber.clear().unwrap();
        assert_eq!(chamber.count(), 0);
        
        // Cleanup
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
