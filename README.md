# Muni

> **Where mathematical proof meets human intuition — a self-evolving, intent-driven language for embodied AI and world models.**

![Status](https://img.shields.io/badge/status-experimental%20%2F%20RFC-blue)
![Paradigm](https://img.shields.io/badge/paradigm-Intent--Driven%20%2B%20Formal%20Verification-emerald)
![Target](https://img.shields.io/badge/target-AI%20Agents%20%26%20World%20Models-orange)
![License](https://img.shields.io/badge/license-MIT-lightgrey)

---

## 🌌 Philosophy

Modern systems languages (like Rust) excel at memory safety and fast, rigorous verification through simple mathematical rules. Meanwhile, emerging AI agent languages explore lightweight formal proofs.

Yet **pure logic alone is not enough for the next era of computing.**

As AI becomes the sensory nervous system of robots and competes through **World Models**, programming is shifting from *"how to compute"* to **"what to intend and perceive."**

**Muni** is built on three core principles:

1. **Human Sensibility as a First-Class Primitive**
   Intuitive programming requires encoding nuance, context, and human-like judgment directly into the language layer — rather than bolting them on as fragile prompts after the fact.
2. **Co-evolution of Proof & Intuition**
   A fast formal verifier ensures safety and determinism, while an intent-based intuition layer enables agents to adapt and generalize across ambiguous, continuous real-world environments.
3. **Structured Intent Type System**
   Instead of arbitrary keywords or flat APIs, Muni models agent cognition and behavior through a rigorous taxonomy of **Intent States** — giving developers a clean, composable type system for perception, alignment, risk, and reflex.

---

## ✨ Key Concepts

### 1. Dual-Layer Architecture
- **Intuition Layer:** Probabilistic, sensory-grounded intent resolution that translates context and nuance into candidate agent actions.
- **Proof Core:** Fast, Rust-inspired static verification of invariants, resource boundaries, and physical safety constraints.

### 2. Cognitive Intent Taxonomy
Agent behavior in Muni is typed not just by *data types*, but by *intent and state domains*:

| Domain | Meaning in Muni | Role in AI Agents / World Models |
| :--- | :--- | :--- |
| **`risk`** | Anomaly, bias, or drift flags | Boundary conditions & safety damping |
| **`aligned`** | Constructive, goal-directed intent | Autonomous optimization & safe alignment |
| **`observed`** | Passive sensory/state outcome | Perception & world-model feedback loops |
| **`reflex`** | Pure, deterministic action | Low-level motor & reactive execution |

*(Detailed taxonomy specifications are maintained under `/rfcs/`.)*

### 3. Self-Evolving Symbolic Set
Unlike strictly static grammar languages, Muni's symbol table is designed to grow through verified experience. When an intuitive pattern is repeatedly validated by the Proof Core and world-model feedback, it can be crystallized into a reusable, first-class symbol.

---

## 🧭 Conceptual Example (`.muni`)

> *Note: Syntax is illustrative and subject to change during the RFC phase.*

```muni
// Declare a sensory-grounded agent with typed intent and formal invariants
agent Observer {
  state: observed.seeing        // Passive perception from world model
  intent: aligned.careful       // Safe, goal-directed intention

  // Intuition layer: context & nuance resolution
  perceive environment {
    when human.stress is sensed with "subtle hesitation" {
      intend gently.yield_space()
    }
  }

  // Proof layer: mathematically verified safety invariant
  invariant safe_boundary {
    assert distance(self, human) >= 0.8m
    assert torque.limit <= MAX_SAFE_TORQUE
  }
}
