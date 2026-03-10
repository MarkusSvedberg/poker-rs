# Poker-RS

A high-performance Texas Hold'em poker simulator written in Rust. This project simulates poker rounds, including dealing hole cards and community cards, and evaluates the best possible 5-card hand for statistical analysis.

## Features

* **Deck and Card Management:** Fully models a standard 52-card deck with suits and ranks. 
* **Accurate Shuffling:** Utilizes the `rand` crate to perform randomized deck shuffling.
* **Table Simulation:** Simulates the dealing of the Flop, Turn, and River, accurately accounting for "burn" cards.
* **Hand Evaluation:** Implements complex logic to evaluate 7 cards (2 hole cards + 5 community cards) and identifies the strongest possible 5-card hand. It can detect all standard poker hand types, from High Card up to a Royal Flush.
* **Statistical Simulation:** The main application runs a simulation of 5,000 poker hands, tallying the frequency of each resulting hand type (e.g., how many Flushes, Full Houses, etc., occurred).

## Dependencies

* `rand` (0.8.5) - Used for RNG and deck shuffling.
* `strum` / `strum_macros` (0.25.0) - Used for efficient enum iteration (e.g., iterating over all Suits and Ranks) and string formatting.

## Usage

Ensure you have Rust and Cargo installed. To run the simulation, simply execute:

```bash
cargo run
