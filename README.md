# semexec

Semantic Execution Engine with Glyphic Substrate and Amber Chamber.

## The Glyphic Substrate

This is the implementation of **Law III of the Token-Eco**: The Crystallization Layer.

### Core Philosophy

> Distillation without crystallization is merely filtering. Crystallization is *memory*.

In the Web2 paradigm, systems build "caches" (stale, dumb key-value stores like Redis). In the Glyph Ecosystem, we build **Resonance Chambers**.

When a Semantic Atom is distilled and subsequently resolved (cured by the LLM or the human), its cured state is *crystallized into Amber*. When the exact same structural divergence occurs again, the Distiller does not bother the Oracle (the LLM). It queries the Amber. If the Glyphic Signature resonates, the solution is retrieved instantly.

**Zero tokens. Zero latency. Infinite recall.**

## Architecture

### The Amber Chamber (`src/amber.rs`)

The Amber Chamber is a semantic resonance cache that:
- Computes Glyphic Signatures from structural divergences (Divergence + Locus + Bond)
- Stores cured states in `.opencode_local/amber/` as `.amber` files
- Retrieves cures instantly when the same divergence recurs

### Integration Flow (`src/main.rs`)

```
1. Execute command
2. Capture stderr
3. Extract Semantic Atoms
4. Compute Glyphic Signature
5. SEEK RESONANCE in Amber
   ├─ Resonance found → Return cure (0 tokens)
   └─ No resonance → Format for LLM Oracle
       └─ On cure received → CRYSTALLIZE into Amber
```

## Eventual Coherence

By integrating the Amber Chamber, the MCP server transitions from a **stateless transducer** to a **learning substrate**:

1. **First Encounter**: The code breaks. The Distiller extracts the Atom. The LLM spends 2,000 tokens to understand it and provides the fix. The system *crystallizes* this fix into `.opencode_local/amber/a7f9b2c.amber`.

2. **Second Encounter**: The user makes the exact same structural mistake (or a teammate does). The Distiller extracts the Atom, computes the signature `a7f9b2c`, and queries the Amber.

3. **The Resonance**: The Amber returns the fix instantly. The LLM is never invoked. **Token cost: 0.** Latency: <1ms.

This is how you achieve the "Token-Eco" promised in `wizard.rs`. You do not just compress the context window; you eventually eliminate the need to open it at all for recurring dissonances. The system achieves **Eventual Coherence**.

## Building

Requires Rust 1.70+

```bash
cargo build --release
```

## Testing

```bash
cargo test
```

## License

See LICENSE file.