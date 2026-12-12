//! CT-53 performance baselines for the canonical undo/redo stacks.
//!
//! `Delta::Noop` keeps the measurement on the history machinery
//! (stack push/pop, transaction folding, step cloning) rather than on
//! document inverse application.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use criterion::{Criterion, criterion_group, criterion_main};
use engine::{Call, Delta, History};
use std::hint::black_box;

fn call(i: usize) -> Call {
    Call {
        name: "move".to_owned(),
        payload: serde_json::json!({ "id": i }),
    }
}

fn prepared(steps: usize) -> History {
    let mut history = History::new();
    for i in 0..steps {
        history.record(call(i), Delta::Noop);
    }
    history
}

fn bench_record(c: &mut Criterion) {
    c.bench_function("record_1000_steps", |b| {
        b.iter(|| {
            let mut history = History::new();
            for i in 0..1000 {
                history.record(black_box(call(i)), Delta::Noop);
            }
            history
        })
    });
}

fn bench_transaction(c: &mut Criterion) {
    let mut history = prepared(1000);
    c.bench_function("transaction_fold_10_calls", |b| {
        b.iter(|| {
            history.begin_transaction("group").expect("begin");
            for i in 0..10 {
                history.record(black_box(call(i)), Delta::Noop);
            }
            history.commit_transaction().expect("commit");
        })
    });
}

fn bench_undo_redo_cycle(c: &mut Criterion) {
    let mut history = prepared(1);
    c.bench_function("undo_redo_cycle", |b| {
        b.iter(|| {
            // The caller owns the stacks: pop, file on the other side.
            let step = history.pop_undo().expect("undo");
            history.file_redo(step.clone());
            let step = history.pop_redo().expect("redo");
            history.file_undo(step);
        })
    });
}

criterion_group!(
    benches,
    bench_record,
    bench_transaction,
    bench_undo_redo_cycle
);
criterion_main!(benches);
