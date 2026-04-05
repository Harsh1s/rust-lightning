#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YearlongCase {
    pub date: &'static str,
    pub seed: u32,
}

pub const CASES: &[YearlongCase] = &[
    YearlongCase { date: "2025-06-10", seed: 780316 },
    YearlongCase { date: "2025-06-11", seed: 276775 },
    YearlongCase { date: "2025-06-20", seed: 13634 },
    YearlongCase { date: "2025-06-21", seed: 167968 },
    YearlongCase { date: "2025-06-22", seed: 571838 },
    YearlongCase { date: "2025-06-27", seed: 834462 },
    YearlongCase { date: "2025-07-02", seed: 857926 },
    YearlongCase { date: "2025-07-18", seed: 66700 },
    YearlongCase { date: "2025-07-27", seed: 48251 },
    YearlongCase { date: "2025-08-02", seed: 412534 },
    YearlongCase { date: "2025-08-19", seed: 771179 },
    YearlongCase { date: "2025-09-12", seed: 350216 },
    YearlongCase { date: "2025-10-03", seed: 936167 },
    YearlongCase { date: "2025-10-04", seed: 689308 },
    YearlongCase { date: "2025-10-15", seed: 595832 },
    YearlongCase { date: "2025-10-20", seed: 147451 },
    YearlongCase { date: "2025-10-24", seed: 727039 },
    YearlongCase { date: "2025-10-25", seed: 911246 },
    YearlongCase { date: "2025-11-02", seed: 215433 },
    YearlongCase { date: "2025-11-05", seed: 648831 },
    YearlongCase { date: "2025-12-07", seed: 198050 },
    YearlongCase { date: "2025-12-14", seed: 607057 },
    YearlongCase { date: "2025-12-27", seed: 487989 },
    YearlongCase { date: "2026-01-05", seed: 982256 },
    YearlongCase { date: "2026-01-08", seed: 281241 },
    YearlongCase { date: "2026-01-09", seed: 188997 },
    YearlongCase { date: "2026-01-11", seed: 957089 },
    YearlongCase { date: "2026-01-12", seed: 586876 },
    YearlongCase { date: "2026-01-14", seed: 856137 },
    YearlongCase { date: "2026-01-24", seed: 756122 },
    YearlongCase { date: "2026-01-30", seed: 514344 },
    YearlongCase { date: "2026-02-08", seed: 248803 },
    YearlongCase { date: "2026-02-10", seed: 600170 },
    YearlongCase { date: "2026-02-14", seed: 842111 },
    YearlongCase { date: "2026-02-22", seed: 297370 },
    YearlongCase { date: "2026-02-27", seed: 790226 },
    YearlongCase { date: "2026-03-06", seed: 758713 },
    YearlongCase { date: "2026-03-20", seed: 53740 },
    YearlongCase { date: "2026-03-21", seed: 42068 },
    YearlongCase { date: "2026-04-03", seed: 537607 },
    YearlongCase { date: "2026-04-04", seed: 532708 },
    YearlongCase { date: "2026-04-05", seed: 715170 },
];

pub const fn case_count() -> usize {
    CASES.len()
}
