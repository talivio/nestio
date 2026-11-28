//! Açı kısıtı (lifli malzeme) ve adım bütçeli belirlenimci arama.
use nestio_core::nest::{self, Event, NestInput, NestPart, PlateSpec, Progress, Solver};
use nestio_core::parts::Shape;
use nestio_core::strip::{self, StripJob, StripResult};
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

struct Threads;
impl Solver for Threads {
    fn width(&self) -> usize {
        2
    }
    fn solve_many(&self, jobs: Vec<StripJob>) -> impl Future<Output = Vec<StripResult>> {
        let out = std::thread::scope(|s| {
            let hs: Vec<_> = jobs.iter().map(|j| s.spawn(move || strip::solve(j))).collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        std::future::ready(out)
    }
}

struct Quiet;
impl Progress for Quiet {
    fn report(&self, _: Event) {}
}

fn block_on<F: Future>(f: F) -> F::Output {
    let mut f = pin!(f);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

fn rounded(w: f64, h: f64, r: f64) -> Vec<[f64; 2]> {
    let mut v = vec![];
    for (cx, cy, a0) in [(w - r, r, -90.0), (w - r, h - r, 0.0), (r, h - r, 90.0), (r, r, 180.0)] {
        for i in 0..=8 {
            let a = f64::to_radians(a0 + 90.0 * i as f64 / 8.0);
            v.push([cx + r * a.cos(), cy + r * a.sin()]);
        }
    }
    v
}

fn input(steps: Option<u64>) -> NestInput {
    let part = |id: &str, ring: Vec<[f64; 2]>, qty, rotations| NestPart { id: id.into(), name: id.into(), shape: Shape { rings: vec![ring] }, qty, rotations };
    NestInput {
        parts: vec![
            part("LIFLI", vec![[0.0, 0.0], [900.0, 0.0], [900.0, 300.0], [0.0, 300.0]], 5, Some(vec![0.0, 180.0])),
            part("DIK", vec![[0.0, 0.0], [250.0, 0.0], [250.0, 700.0], [0.0, 700.0]], 3, Some(vec![90.0, 270.0])),
            part("YAY", rounded(500.0, 400.0, 120.0), 4, None),
        ],
        plates: vec![PlateSpec { name: "P".into(), w: 2440.0, h: 1220.0, count: None }],
        gap: 10.0,
        margin: 10.0,
        secs: 2.0,
        fill_holes: true,
        improve: true,
        seed: 3,
        steps,
    }
}

#[test]
fn kisitli_parcalar_yalniz_izinli_acida() {
    let inp = input(Some(60));
    let out = block_on(nest::nest(&inp, &Threads, &Quiet));
    assert!(out.check.ok, "denetim: {:?}", out.check.errors);
    assert!(out.unplaced.is_empty());
    let near = |a: f64, b: f64| {
        let d = (a - b).rem_euclid(360.0);
        d.min(360.0 - d) < 1e-3
    };
    for it in out.plates.iter().flat_map(|p| &p.items) {
        match it.part {
            0 => assert!(near(it.rot, 0.0) || near(it.rot, 180.0), "LIFLI açı {}", it.rot),
            1 => assert!(near(it.rot, 90.0) || near(it.rot, 270.0), "DIK açı {}", it.rot),
            _ => {}
        }
    }
}

#[test]
fn adim_butcesi_belirlenimci() {
    let a = block_on(nest::nest(&input(Some(60)), &Threads, &Quiet));
    let b = block_on(nest::nest(&input(Some(60)), &Threads, &Quiet));
    assert_eq!(serde_json::to_string(&a.plates).unwrap(), serde_json::to_string(&b.plates).unwrap());
}
