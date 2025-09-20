use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};
use universal_date_parser::{UniversalDateParser, ParserConfig, TimezoneStrategy};

fn benchmark_parsing(c: &mut Criterion) {
    let parser = UniversalDateParser::new();
    
    let test_dates = vec![
        ("2023-12-25T15:30:45Z", "ISO 8601 DateTime"),
        ("2023-12-25", "ISO 8601 Date"),
        ("12/25/2023", "US Format"),
        ("25/12/2023", "European Format"),
        ("1703520645", "Unix Timestamp"),
        ("1703520645000", "Unix Timestamp (ms)"),
    ];
    
    let mut group = c.benchmark_group("date_parsing");
    
    for (date_str, format_name) in test_dates {
        group.bench_with_input(
            BenchmarkId::new("parse", format_name),
            &date_str,
            |b, &input| {
                b.iter(|| parser.parse(input))
            },
        );
    }
    
    group.finish();
}

fn benchmark_bulk_parsing(c: &mut Criterion) {
    let parser = UniversalDateParser::new();
    
    let test_data = vec![
        "2023-01-01T00:00:00Z",
        "2023-02-14T12:30:45Z",
        "03/15/2023",
        "16/04/2023",
        "May 25, 2023",
        "1672531200",
        "yesterday",
        "2023-06-30",
        "07.08.2023",
        "2023/09/10",
    ];
    
    c.bench_function("bulk_parsing", |b| {
        b.iter(|| {
            for date_str in &test_data {
                let _ = parser.parse(date_str);
            }
        })
    });
}

fn benchmark_configuration_impact(c: &mut Criterion) {
    let default_parser = UniversalDateParser::new();
    
    let strict_config = ParserConfig {
        strict_mode: true,
        ..Default::default()
    };
    let strict_parser = UniversalDateParser::with_config(strict_config);
    
    let fuzzy_config = ParserConfig {
        fuzzy_parsing: true,
        prefer_dmy: true,
        ..Default::default()
    };
    let fuzzy_parser = UniversalDateParser::with_config(fuzzy_config);
    
    let test_date = "01/02/2023";
    
    let mut group = c.benchmark_group("configuration_impact");
    
    group.bench_function("default", |b| {
        b.iter(|| default_parser.parse(test_date))
    });
    
    group.bench_function("strict", |b| {
        b.iter(|| strict_parser.parse(test_date))
    });
    
    group.bench_function("fuzzy", |b| {
        b.iter(|| fuzzy_parser.parse(test_date))
    });
    
    group.finish();
}

fn benchmark_all_possibilities(c: &mut Criterion) {
    let parser = UniversalDateParser::new();
    let ambiguous_date = "01/02/2023";
    
    c.bench_function("parse_all_possibilities", |b| {
        b.iter(|| parser.parse_all_possibilities(ambiguous_date))
    });
}

criterion_group!(
    benches,
    benchmark_parsing,
    benchmark_bulk_parsing,
    benchmark_configuration_impact,
    benchmark_all_possibilities
);
criterion_main!(benches);
