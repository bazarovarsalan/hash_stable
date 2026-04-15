use crate::utils::{generate_unique_strings, measure_time, HashFn};
use rand::thread_rng;
use rand::Rng;
use rayon::prelude::*;
use std::collections::HashSet;

/// Тест коллизий на усечённых хэшах
pub fn test_collisions_truncated(
    hash_fn: &HashFn,
    name: &str,
    num_strings: usize,
    truncate_bits: usize,
) -> (usize, f64, std::time::Duration) {
    println!(
        "  Тестирование коллизий {} ({} строк, усечение {} бит)...",
        name, num_strings, truncate_bits
    );

    let strings = generate_unique_strings(num_strings, 16, 256);
    let truncate_bytes = (truncate_bits + 7) / 8;

    let (hashes, duration) = measure_time(|| {
        strings
            .par_iter()
            .map(|s| {
                let full_hash = hash_fn(s);
                let mut truncated = vec![0u8; truncate_bytes];
                if truncate_bytes <= full_hash.len() {
                    truncated.copy_from_slice(&full_hash[..truncate_bytes]);
                }
                truncated
            })
            .collect::<Vec<_>>()
    });

    // Поиск коллизий
    let mut seen = HashSet::new();
    let mut collisions = 0;

    for h in hashes {
        if seen.contains(&h) {
            collisions += 1;
        } else {
            seen.insert(h);
        }
    }

    let total_pairs = (num_strings * (num_strings - 1)) / 2;
    let collision_rate = if total_pairs > 0 {
        (collisions as f64 / total_pairs as f64) * 100.0
    } else {
        0.0
    };

    let theoretical = (1.0 / (1u64 << truncate_bits) as f64) * 100.0;

    println!(
        "    Коллизий: {}, Коэффициент: {:.6}% (теория: {:.6}%)",
        collisions, collision_rate, theoretical
    );

    (collisions, collision_rate, duration)
}

/// Тест распределения XOR (хи-квадрат)
pub fn test_collisions_xor_distribution(
    hash_fn: &HashFn,
    name: &str,
    num_strings: usize,
    sample_size: usize,
) -> (f64, std::time::Duration) {
    println!("  Тест распределения XOR для {}...", name);

    let strings = generate_unique_strings(num_strings, 16, 256);

    let (hashes, duration) =
        measure_time(|| strings.par_iter().map(|s| hash_fn(s)).collect::<Vec<_>>());

    let mut rng = thread_rng();
    let hash_bits = hashes[0].len() * 8;
    let mut xor_weights = vec![0u32; hash_bits];

    let effective_sample = sample_size.min(num_strings * (num_strings - 1));

    for _ in 0..effective_sample {
        let i = rng.gen_range(0..num_strings);
        let j = rng.gen_range(0..num_strings);
        if i == j {
            continue;
        }

        let xor: Vec<u8> = hashes[i]
            .iter()
            .zip(hashes[j].iter())
            .map(|(a, b)| a ^ b)
            .collect();

        for (byte_idx, &byte) in xor.iter().enumerate() {
            for bit_idx in 0..8 {
                let bit_pos = byte_idx * 8 + bit_idx;
                if bit_pos < hash_bits && (byte & (1 << bit_idx)) != 0 {
                    xor_weights[bit_pos] += 1;
                }
            }
        }
    }

    // Хи-квадрат тест
    let expected = effective_sample as f64 / 2.0;
    let mut chi_square = 0.0;
    for &count in &xor_weights {
        let diff = count as f64 - expected;
        chi_square += diff * diff / expected;
    }

    let degrees_of_freedom = hash_bits;
    let chi_normalized = chi_square / degrees_of_freedom as f64;

    println!(
        "    Хи-квадрат нормализованный: {:.4} (идеал = 1.0)",
        chi_normalized
    );

    (chi_normalized, duration)
}
