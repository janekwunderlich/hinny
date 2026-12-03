struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn normal(&mut self) -> f32 {
        (0..4).map(|_| (self.next() % 1_000_000) as f32 / 1_000_000.0).sum::<f32>() - 2.0
    }
}

/// Clustered, like embeddings: 1,000 topics, each vector a topic centre plus noise. With the
/// topic of each.
pub fn synthetic(n: usize, dims: usize) -> (Vec<f32>, Vec<usize>) {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let topics: Vec<Vec<f32>> = (0..1000).map(|_| (0..dims).map(|_| rng.normal()).collect()).collect();
    let mut out = Vec::with_capacity(n * dims);
    let mut of = Vec::with_capacity(n);
    for _ in 0..n {
        let topic = (rng.next() % 1000) as usize;
        of.push(topic);
        out.extend(topics[topic].iter().map(|c| c + 0.8 * rng.normal()));
    }
    (out, of)
}

/// Each row made 1/√spread to √spread times as long (evenly on a logarithmic scale): each by
/// itself, or (SPREAD_BY=topic) every row of a topic by the same factor.
pub fn spread_lengths(data: &mut [f32], dims: usize, spread: f32, topics: &[usize]) {
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let by_topic = std::env::var("SPREAD_BY").is_ok_and(|by| by == "topic");
    let of_topic: Vec<f32> = (0..1000).map(|_| (rng.next() % 1_000_000) as f32 / 1_000_000.0).collect();
    for (row, &topic) in data.chunks_exact_mut(dims).zip(topics) {
        let place = if by_topic { of_topic[topic] } else { (rng.next() % 1_000_000) as f32 / 1_000_000.0 };
        let factor = spread.powf(place - 0.5);
        row.iter_mut().for_each(|x| *x *= factor);
    }
}
