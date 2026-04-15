use rand::rngs::ThreadRng;
use rand::Rng;
use std::collections::HashSet;
use std::time::{Duration, Instant};

/// Генерация случайной строки заданной длины
pub fn random_bytes(rng: &mut ThreadRng, len: usize) -> Vec<u8> {
    (0..len).map(|_| rng.gen()).collect()
}

/// Генерация множества уникальных строк (для теста коллизий)
pub fn generate_unique_strings(count: usize, min_len: usize, max_len: usize) -> Vec<Vec<u8>> {
    let mut rng = rand::thread_rng();
    let mut strings = Vec::with_capacity(count);
    let mut seen = HashSet::new();

    while strings.len() < count {
        let len = rng.gen_range(min_len..max_len);
        let bytes = random_bytes(&mut rng, len);
        if !seen.contains(&bytes) {
            seen.insert(bytes.clone());
            strings.push(bytes);
        }
    }

    strings
}

/// Тип для хэш-функции
pub type HashFn = Box<dyn Fn(&[u8]) -> Vec<u8> + Send + Sync>;

/// Измерение времени выполнения
pub fn measure_time<F, T>(f: F) -> (T, Duration)
where
    F: FnOnce() -> T,
{
    let start = Instant::now();
    let result = f();
    (result, start.elapsed())
}
