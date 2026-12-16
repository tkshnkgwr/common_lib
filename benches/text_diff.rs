//! `common_lib::text::compute_diff`（LCS 行単位差分計算）のベンチマーク。

use common_lib::text::compute_diff;
use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;

/// 指定行数の元テキストと、約20%の行を変更・追加・削除した新テキストを生成します。
fn generate_diff_pair(lines: usize) -> (String, String) {
    let mut old_lines = Vec::with_capacity(lines);
    let mut new_lines = Vec::with_capacity(lines);

    for i in 0..lines {
        let base = format!("line_{i:05}: common_lib benchmark payload text content");
        old_lines.push(base.clone());

        match i % 10 {
            // 10行に1行を変更
            2 => new_lines.push(format!(
                "line_{i:05}: MODIFIED benchmark payload text content"
            )),
            // 10行に1行を削除し、別の位置に新規行を追加
            5 => {}
            8 => {
                new_lines.push(base);
                new_lines.push(format!("line_{i:05}_ins: INSERTED extra benchmark line"));
            }
            _ => new_lines.push(base),
        }
    }

    (old_lines.join("\n"), new_lines.join("\n"))
}

/// 行数スケール別（50 / 200 / 500行）の LCS 差分計算ベンチマーク。
fn bench_compute_diff_by_size(c: &mut Criterion) {
    let mut group = c.benchmark_group("compute_diff/by_size");

    for &lines in &[50usize, 200, 500] {
        let (old_text, new_text) = generate_diff_pair(lines);
        group.throughput(Throughput::Elements(lines as u64));
        group.bench_with_input(BenchmarkId::from_parameter(lines), &lines, |b, _| {
            b.iter(|| compute_diff(black_box(&old_text), black_box(&new_text)));
        });
    }

    group.finish();
}

/// 変更パターン別（完全一致 / 部分変更 / 全行不一致、各200行）のベンチマーク。
fn bench_compute_diff_by_pattern(c: &mut Criterion) {
    let mut group = c.benchmark_group("compute_diff/by_pattern_200");
    let lines = 200usize;
    group.throughput(Throughput::Elements(lines as u64));

    let (old_partial, new_partial) = generate_diff_pair(lines);
    let identical_text = old_partial.clone();
    let completely_different: String = (0..lines)
        .map(|i| format!("different_line_{i:05}: completely replaced content"))
        .collect::<Vec<_>>()
        .join("\n");

    group.bench_function("identical", |b| {
        b.iter(|| compute_diff(black_box(&identical_text), black_box(&identical_text)));
    });

    group.bench_function("partial_diff", |b| {
        b.iter(|| compute_diff(black_box(&old_partial), black_box(&new_partial)));
    });

    group.bench_function("completely_different", |b| {
        b.iter(|| compute_diff(black_box(&identical_text), black_box(&completely_different)));
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_compute_diff_by_size,
    bench_compute_diff_by_pattern
);
criterion_main!(benches);
