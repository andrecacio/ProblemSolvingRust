# Problem Solving in Rust: Concurrency & System-Level Challenges

A curated collection of system-level challenges and thread synchronization problems solved in Rust. This repository demonstrates practical implementations of safe concurrency, memory management, and deadlock prevention using Rust's standard library.

## 🛠️ Technologies & Concepts
* **Language:** Rust
* **Concurrency Primitives:** `std::thread`, `std::sync::{Arc, Mutex, Condvar}`
* **Message Passing:** Multiple Producer, Single Consumer (`mpsc`) channels
* **System Concepts:** Lock hierarchies, circular wait prevention, thread scheduling.

---

## 📂 Projects Breakdown

### 1. Thread Synchronization & Message Passing (`/arbitrage`)
*Note: This module focuses on the arbitrary/conditional scheduling of threads rather than financial arbitrage.*
This project demonstrates advanced thread communication and synchronization. 
* **How it works:** It spawns multiple threads that perform arbitrary work (simulated by random delays) and communicate their status back to the main thread via an `mpsc` channel.
* **Key feature:** It utilizes a `Condvar` (Condition Variable) paired with a `Mutex` to block the main loop efficiently until specific thread states are met, avoiding CPU-heavy busy-waiting.

### 2. Deadlock Prevention (`/possiblydeadlock`)
A practical demonstration of handling multiple shared resources across multiple threads without falling into deadlock states.
* **How it works:** Multiple threads attempt to mutate two shared vectors (`vec1` and `vec2`) protected by `Mutex` and shared via `Arc` (Atomic Reference Counting).
* **Key feature:** The code explicitly addresses the concept of **Circular Wait**. By enforcing a strict Lock Hierarchy (always locking `vec1` before `vec2` across all threads), it structurally guarantees that a deadlock cannot occur, ensuring thread safety.

---

## 🚀 How to Run

Navigate into any of the project directories and use Cargo to compile and run:

```bash
cd possiblydeadlock
cargo run
