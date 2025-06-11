#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YearlongCase {
    pub date: &'static str,
    pub seed: u32,
}

pub const CASES: &[YearlongCase] = &[
    YearlongCase { date: "2025-06-10", seed: 780316 },
    YearlongCase { date: "2025-06-11", seed: 276775 },
];

pub const fn case_count() -> usize {
    CASES.len()
}
