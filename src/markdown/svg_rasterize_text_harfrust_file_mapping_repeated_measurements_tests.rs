use super::*;

fn timed_lazy(path: &std::path::Path, expected_index: u32) -> Result<TimedArm, String> {
    let (database, face) = database_for_index(path, expected_index)?;
    let index = database
        .face(face)
        .ok_or("file face metadata missing")?
        .index;
    let generation =
        super::super::super::super::super::font::font_source_generation(&database, face);
    let key = super::super::super::entry::CacheKey::File {
        path: path.to_path_buf(),
        generation: generation.clone(),
        face_index: index,
    };
    let start = Instant::now();
    let lazy =
        super::super::super::entry::lazy_file_font(&database, face, path, index, key, generation)
            .map_err(|error| error.to_string())?
            .ok_or("lazy file font missing")?;
    let widths = shape_widths(&lazy)?;
    Ok(TimedArm {
        elapsed_ns: start.elapsed().as_nanos(),
        index,
        widths,
    })
}

fn timed_mapped(path: &std::path::Path, index: u32) -> Result<TimedArm, String> {
    let start = Instant::now();
    let mapped = mapped_font(path, index)?;
    let widths = shape_widths(&mapped)?;
    Ok(TimedArm {
        elapsed_ns: start.elapsed().as_nanos(),
        index,
        widths,
    })
}

fn median(samples: &[u128]) -> u128 {
    let mut ordered = samples.to_vec();
    ordered.sort_unstable();
    ordered[ordered.len() / 2]
}

fn run_pair(
    path: &std::path::Path,
    index: u32,
    lazy_first: bool,
) -> Result<(TimedArm, TimedArm), String> {
    let (lazy, mapped) = if lazy_first {
        (timed_lazy(path, index)?, timed_mapped(path, index)?)
    } else {
        let mapped = timed_mapped(path, index)?;
        let lazy = timed_lazy(path, index)?;
        (lazy, mapped)
    };
    assert_eq!(lazy.index, index);
    assert_eq!(mapped.index, index);
    assert_eq!(lazy.widths, mapped.widths);
    Ok((lazy, mapped))
}

struct RepeatedSamples {
    orders: Vec<&'static str>,
    lazy_ns: Vec<u128>,
    mapped_ns: Vec<u128>,
}

fn collect_repeated_samples(path: &std::path::Path, index: u32) -> Result<RepeatedSamples, String> {
    let mut samples = RepeatedSamples {
        orders: Vec::with_capacity(PAIR_COUNT),
        lazy_ns: Vec::with_capacity(PAIR_COUNT),
        mapped_ns: Vec::with_capacity(PAIR_COUNT),
    };
    for pair in 0..PAIR_COUNT {
        let lazy_first = pair % 2 == 0;
        let (lazy, mapped) = run_pair(path, index, lazy_first)?;
        samples.lazy_ns.push(lazy.elapsed_ns);
        samples.mapped_ns.push(mapped.elapsed_ns);
        samples.orders.push(if lazy_first {
            "lazy-first"
        } else {
            "mapped-first"
        });
    }
    Ok(samples)
}

fn print_repeated_observation(
    label: &str,
    index: u32,
    before_sha: &str,
    after_sha: &str,
    orders: Vec<&str>,
    lazy_ns: Vec<u128>,
    mapped_ns: Vec<u128>,
) {
    let lazy_median = median(&lazy_ns);
    let mapped_median = median(&mapped_ns);
    println!(
        "{}",
        serde_json::json!({
            "fixture": label,
            "pairs": PAIR_COUNT,
            "faceIndex": index,
            "sourceSha256Before": before_sha,
            "sourceSha256After": after_sha,
            "pairOrders": orders,
            "lazyCreateAndShapeNs": lazy_ns,
            "fontiqueMappedCreateAndShapeNs": mapped_ns,
            "lazyCreateAndShapeMedianNs": lazy_median,
            "fontiqueMappedCreateAndShapeMedianNs": mapped_median,
            "metricsEqual": true,
            "rssMeasurement": false,
            "performanceAcceptance": false,
        })
    );
}

pub(super) fn run_repeated_probe(
    label: &str,
    path: &std::path::Path,
    index: u32,
    expected_sha: &str,
) -> Result<(), String> {
    let samples = collect_repeated_samples(path, index)?;
    let after_sha = source_sha(path)?;
    assert_eq!(after_sha, expected_sha);
    print_repeated_observation(
        label,
        index,
        expected_sha,
        &after_sha,
        samples.orders,
        samples.lazy_ns,
        samples.mapped_ns,
    );
    Ok(())
}
