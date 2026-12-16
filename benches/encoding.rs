//! `common_lib::encoding::detect_encoding`（文字コード自動判定）のベンチマーク。

use common_lib::encoding::detect_encoding;
use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use encoding_rs::{EUC_JP, SHIFT_JIS};
use std::hint::black_box;

/// 指定バイト数以上になるようサンプル文字列を繰り返して生成します。
fn repeat_to_size(unit: &str, target_bytes: usize) -> String {
    let repeats = (target_bytes / unit.len().max(1)) + 1;
    unit.repeat(repeats)
}

/// 文字コード別・データサイズ別（1KB / 64KB / 256KB）の判定速度ベンチマーク。
fn bench_detect_encoding(c: &mut Criterion) {
    let ascii_unit = "The quick brown fox jumps over the lazy dog 0123456789.\n";
    let jp_unit = "これは common_lib の文字コード自動判定ベンチマーク用の日本語テキストです。\n";

    for &(label, size) in &[
        ("1KB", 1024usize),
        ("64KB", 64 * 1024),
        ("256KB", 256 * 1024),
    ] {
        let mut group = c.benchmark_group(format!("detect_encoding/{label}"));

        // 1. ASCII のみ (UTF-8)
        let ascii_bytes = repeat_to_size(ascii_unit, size).into_bytes();
        group.throughput(Throughput::Bytes(ascii_bytes.len() as u64));
        group.bench_with_input(
            BenchmarkId::new("utf8_ascii", ascii_bytes.len()),
            &ascii_bytes,
            |b, data| b.iter(|| detect_encoding(black_box(data))),
        );

        // 2. 日本語 UTF-8 (BOM なし)
        let utf8_jp_str = repeat_to_size(jp_unit, size);
        let utf8_jp_bytes = utf8_jp_str.as_bytes().to_vec();
        group.throughput(Throughput::Bytes(utf8_jp_bytes.len() as u64));
        group.bench_with_input(
            BenchmarkId::new("utf8_japanese", utf8_jp_bytes.len()),
            &utf8_jp_bytes,
            |b, data| b.iter(|| detect_encoding(black_box(data))),
        );

        // 3. UTF-8 (BOM あり)
        let mut utf8_bom_bytes = vec![0xEF, 0xBB, 0xBF];
        utf8_bom_bytes.extend_from_slice(&utf8_jp_bytes);
        group.throughput(Throughput::Bytes(utf8_bom_bytes.len() as u64));
        group.bench_with_input(
            BenchmarkId::new("utf8_bom", utf8_bom_bytes.len()),
            &utf8_bom_bytes,
            |b, data| b.iter(|| detect_encoding(black_box(data))),
        );

        // 4. Shift_JIS 日本語
        let (sjis_cow, _, _) = SHIFT_JIS.encode(&utf8_jp_str);
        let sjis_bytes = sjis_cow.into_owned();
        group.throughput(Throughput::Bytes(sjis_bytes.len() as u64));
        group.bench_with_input(
            BenchmarkId::new("shift_jis", sjis_bytes.len()),
            &sjis_bytes,
            |b, data| b.iter(|| detect_encoding(black_box(data))),
        );

        // 5. EUC-JP 日本語
        let (euc_cow, _, _) = EUC_JP.encode(&utf8_jp_str);
        let euc_bytes = euc_cow.into_owned();
        group.throughput(Throughput::Bytes(euc_bytes.len() as u64));
        group.bench_with_input(
            BenchmarkId::new("euc_jp", euc_bytes.len()),
            &euc_bytes,
            |b, data| b.iter(|| detect_encoding(black_box(data))),
        );

        // 6. バイナリデータ (Unknown)
        let mut binary_bytes = vec![0x41u8; size];
        binary_bytes[size / 2] = 0x00;
        group.throughput(Throughput::Bytes(binary_bytes.len() as u64));
        group.bench_with_input(
            BenchmarkId::new("binary_unknown", binary_bytes.len()),
            &binary_bytes,
            |b, data| b.iter(|| detect_encoding(black_box(data))),
        );

        group.finish();
    }
}

criterion_group!(benches, bench_detect_encoding);
criterion_main!(benches);
