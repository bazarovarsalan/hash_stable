use crate::utils::{measure_time, random_bytes, HashFn};
use rand::thread_rng;
use rand::Rng;
use rayon::prelude::*;

/// Тест лавинного эффекта для одной хэш-функции
/// Возвращает средний процент изменившихся битов, стандартное отклонение и время
pub fn test_avalanche_effect(
    hash_fn: &HashFn,
    name: &str,
    num_tests: usize,
    input_len: usize,
) -> (f64, f64, std::time::Duration) {
    println!(
        "  Тестирование лавинного эффекта {} ({} итераций)...",
        name, num_tests
    );

    let (results, duration) = measure_time(|| {
        (0..num_tests)
            .into_par_iter()
            .map(|_| {
                let mut rng = thread_rng();
                let original = random_bytes(&mut rng, input_len);
                let original_hash = hash_fn(&original);

                // Выбираем случайный бит для инверсии
                let bit_pos = rng.gen_range(0..input_len * 8);
                let byte_idx = bit_pos / 8;
                let bit_idx = bit_pos % 8;

                let mut modified = original.clone();
                modified[byte_idx] ^= 1 << bit_idx;

                let modified_hash = hash_fn(&modified);

                // Подсчёт различающихся битов
                let differing_bits: u32 = original_hash
                    .iter()
                    .zip(modified_hash.iter())
                    .map(|(a, b)| (a ^ b).count_ones())
                    .sum();

                // Процент от длины хэша (256 бит)
                let hash_bits = original_hash.len() * 8;
                (differing_bits as f64 / hash_bits as f64) * 100.0
            })
            .collect::<Vec<f64>>()
    });

    // Статистика
    let sum: f64 = results.iter().sum();
    let mean = sum / num_tests as f64;

    let variance = results.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / num_tests as f64;
    let std_dev = variance.sqrt();

    println!(
        "    Средний процент изменений: {:.2}% ± {:.2}%",
        mean, std_dev
    );
    println!("    Теоретический идеал: 50.00%");

    (mean, std_dev, duration)
}
