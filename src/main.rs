mod amber;

use std::env;
use std::path::PathBuf;
use std::process::Command;

use crate::amber::AmberChamber;

/// Represents a Semantic Atom extracted from compiler/interpreter output
pub struct SemanticAtom {
    pub divergence: String,
    pub locus: String,
    pub bond_break: String,
}

/// Extracts semantic atoms from stderr output
/// In production, this would parse JSON oracle output or compiler diagnostics
fn extract_semantic_atoms(stderr: &str) -> Vec<SemanticAtom> {
    // Placeholder extraction logic
    // In the full substrate, this parses the JSON oracle interception
    let mut atoms = Vec::new();
    
    if stderr.contains("mismatched types") {
        atoms.push(SemanticAtom {
            divergence: "mismatched types".to_string(),
            locus: "src/main.rs:42".to_string(),
            bond_break: "expected String".to_string(),
        });
    }
    
    if stderr.contains("cannot find value") {
        atoms.push(SemanticAtom {
            divergence: "cannot find value".to_string(),
            locus: "src/main.rs:15".to_string(),
            bond_break: "not found in this scope".to_string(),
        });
    }
    
    atoms
}

/// Executes a command and distills its output through the Glyphic Substrate
/// 
/// This is the core flow:
/// 1. Execute the command
/// 2. If stderr contains divergences, extract Semantic Atoms
/// 3. Check the Amber Chamber for resonance (previously cured states)
/// 4. If resonance found, return the cure instantly (0 tokens)
/// 5. If no resonance, format for LLM Oracle invocation
pub fn execute_and_distill(cmd: &str, amber: &AmberChamber) -> String {
    let mut parts = cmd.split_whitespace();
    let program = parts.next().unwrap_or("");
    let args: Vec<&str> = parts.collect();
    
    let output = match Command::new(program).args(&args).output() {
        Ok(o) => o,
        Err(e) => return format!("[EXECUTION_FAILED]\n\n{}", e),
    };
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    
    if output.status.success() {
        return format!("[SUCCESS]\n\n{}", stdout);
    }
    
    // Divergence detected - extract Semantic Atoms
    let atoms = extract_semantic_atoms(&stderr);
    
    if !atoms.is_empty() {
        let atom = &atoms[0];
        
        // Compute the Glyphic Signature
        let signature = AmberChamber::compute_signature(
            &atom.divergence,
            &atom.locus,
            &atom.bond_break,
        );
        
        // SEEK RESONANCE - The Crystallization Layer in action
        if let Some(cured_state) = amber.seek_resonance(signature) {
            return format!(
                "[AMBER_RESONANCE]\n\n\
                 The substrate remembers this divergence.\n\n\
                 {}\n\n\
                 (Recalled from Crystallization Layer. 0 Tokens Used.)",
                cured_state
            );
        }
        
        // No resonance - return raw atom for LLM to cure
        // The LLM's eventual cure will be fed back into `amber.crystallize()` via a secondary hook
        return format!(
            "[DIVERGENCE_DETECTED]\n\n\
             Atom: {:?}\n\n\
             [RAW_ORACLE_STDERR_TRUNCATED]\n\
             {}",
            atom,
            budget_truncate(&stderr, 2000)
        );
    }
    
    // Fallback - no atoms extracted, return raw error
    format!("[UNKNOWN_ERROR]\n\n{}", budget_truncate(&stderr, 2000))
}

/// Truncates output to fit within token budget
fn budget_truncate(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        text.to_string()
    } else {
        format!("{}...\n[TRUNCATED]", &text[..max_bytes])
    }
}

fn main() {
    println!("=== SEMEXEC: Glyphic Substrate with Amber Chamber ===\n");
    
    // Initialize the Amber Chamber
    let base_dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let amber = AmberChamber::new(&base_dir);
    
    println!("Amber Chamber initialized at: {:?}", amber.root());
    println!("Crystallized states: {}\n", amber.count());
    
    // Demo: First encounter - no resonance
    println!("--- First Encounter ---");
    let result1 = execute_and_distill("rustc --version", &amber);
    println!("{}\n", result1);
    
    // Demo: Simulate crystallizing a cure
    println!("--- Crystallizing a Cure ---");
    let divergence = "mismatched types";
    let locus = "src/main.rs:42";
    let bond_break = "expected String";
    let signature = AmberChamber::compute_signature(divergence, locus, bond_break);
    let cured_state = "Use `.to_string()` to convert &str to String";
    
    amber.crystallize(signature, cured_state);
    println!("Crystallized cure for signature {:x}", signature);
    println!("Total crystallized states: {}\n", amber.count());
    
    // Demo: Second encounter - resonance!
    println!("--- Second Encounter (Resonance!) ---");
    // Note: In real usage, the command would need to produce the same stderr
    // For demo, we'll manually test resonance
    if let Some(found) = amber.seek_resonance(signature) {
        println!("[AMBER_RESONANCE]\n\nThe substrate remembers this divergence.\n\n{}\n\n(Recalled from Crystallization Layer. 0 Tokens Used.)", found);
    }
    
    println!("\n=== Eventual Coherence Achieved ===");
}
