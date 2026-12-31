//! The spine's totality and aliasing refusals (Phase 779, DECISIONS.md D23): no
//! input in this file panics, and no value is written as the bytes of a
//! different value where the writer is the guarded one. And the refusal of a
//! cyclic DAG (Phase 824, D25), and of a decimal past the digit limit (Phase
//! 827, D26).

use fuaran_core::chain::{self, Anchor, BreakReason};
use fuaran_core::column::{
    AggFn, AggregateError, Cell, Column, ColumnError, ColumnType, DataSource, Table, decode,
    try_encode,
};
use fuaran_core::dag::{AppendFault, Dag, DagBreak, DagBreakReason, DagNode, node_id};
use fuaran_core::decimal::{self, RoundingMode};
use fuaran_core::field::Field;
use fuaran_core::json::{JVal, PathSeg, RenderFault, render_canonical, try_render_canonical};
use fuaran_core::number::format_finite_double;

fn human(id: &str) -> chain::Actor {
    chain::Actor::Human { id: id.to_string() }
}

// ─── the number form ────────────────────────────────────────────────────────

#[test]
fn the_finite_layout_writes_a_non_finite_float_as_its_round_trip_token_and_does_not_panic() {
    // The reference's `FloatLayout.finite` is `Double.ToString("R")`, whose
    // answer for the three specials is the bare token: text no reader takes,
    // and the bytes of no string.
    assert_eq!(format_finite_double(f64::NAN), "NaN");
    assert_eq!(format_finite_double(f64::INFINITY), "Infinity");
    assert_eq!(format_finite_double(f64::NEG_INFINITY), "-Infinity");
    assert_eq!(format_finite_double(1.5), "1.5");
}

// ─── the guarded canonical writer ───────────────────────────────────────────

#[test]
fn the_guarded_writer_refuses_a_non_finite_number_where_the_unguarded_one_aliases_a_string() {
    for (n, token) in [
        (f64::NAN, "NaN"),
        (f64::INFINITY, "Infinity"),
        (f64::NEG_INFINITY, "-Infinity"),
    ] {
        let num = JVal::Obj(vec![(
            "a".to_string(),
            JVal::Arr(vec![JVal::Bool(true), JVal::Num(n)]),
        )]);
        let text = JVal::Obj(vec![(
            "a".to_string(),
            JVal::Arr(vec![JVal::Bool(true), JVal::Str(token.to_string())]),
        )]);
        // The unguarded writer is the reference's cross-host write: the canonical
        // float rule quotes the token, so the two values share bytes.
        assert_eq!(render_canonical(&num), render_canonical(&text));
        // The guarded writer refuses the number, at its path, and writes the string.
        assert_eq!(
            try_render_canonical(&num),
            Err(RenderFault::NonFiniteFloat {
                path: vec![PathSeg::Key("a".to_string()), PathSeg::Index(1)],
                token: token.to_string(),
            })
        );
        assert_eq!(
            try_render_canonical(&text).as_deref(),
            Ok(render_canonical(&text).as_str())
        );
    }
}

#[test]
fn the_guarded_writer_answers_the_unguarded_bytes_over_a_finite_value_at_any_depth() {
    let mut v = JVal::Num(2.0);
    for _ in 0..1_000 {
        v = JVal::Arr(vec![v]);
    }
    assert_eq!(try_render_canonical(&v), Ok(render_canonical(&v)));
}

// ─── the decimal ────────────────────────────────────────────────────────────

#[test]
fn truncation_reaches_i64_min_and_refuses_one_past_it() {
    assert_eq!(
        decimal::truncate_to_i64("-9223372036854775808"),
        Some(i64::MIN)
    );
    assert_eq!(
        decimal::truncate_to_i64("-9223372036854775808.9"),
        Some(i64::MIN)
    );
    assert_eq!(decimal::truncate_to_i64("-9223372036854775809"), None);
    assert_eq!(
        decimal::truncate_to_i64("9223372036854775807"),
        Some(i64::MAX)
    );
    assert_eq!(decimal::truncate_to_i64("9223372036854775808"), None);
    let long = format!("1{}", "0".repeat(100_000));
    assert_eq!(decimal::truncate_to_i64(&long), None);
    assert_eq!(decimal::truncate_to_i64("-0.5"), Some(0));
}

// The digit limit (Phase 827, DECISIONS.md D26). The reference's vectors reach
// this crate with its next Core pin; until then these cases hold the limit, and
// each of the reference's new vectors is one of them.

fn nines(n: usize) -> String {
    "9".repeat(n)
}

#[test]
fn a_decimal_at_the_digit_limit_answers_and_one_digit_more_is_refused_by_every_function() {
    let limit = 4096;
    assert_eq!(decimal::MAX_DIGITS, limit);
    for text in [
        nines(limit),
        "1.50".into(),
        String::new(),
        nines(limit) + "9x",
    ] {
        assert!(!decimal::is_past_digit_limit(&text));
    }
    let (at, past) = (nines(limit), nines(limit + 1));
    assert_eq!(decimal::try_canonical(&at).as_deref(), Some(at.as_str()));
    // The sign, the point and every zero the canonical form does not write are
    // free; the lone `0` of an integer part is a digit.
    let spread = format!("-{}.{}", nines(1999), nines(limit - 1999));
    let padded = format!("-00{}00", &spread[1..]);
    assert_eq!(decimal::try_canonical(&padded), Some(spread));
    let lone = format!("0.{}", nines(limit));
    for text in [past.as_str(), lone.as_str()] {
        assert_eq!(decimal::try_canonical(text), None);
        assert!(decimal::is_past_digit_limit(text));
        assert!(!decimal::is_canonical(text));
        assert_eq!(decimal::compare(text, "1"), None);
        assert_eq!(decimal::compare("1", text), None);
        assert_eq!(decimal::add(text, "1"), None);
        assert_eq!(decimal::sub("1", text), None);
        assert_eq!(decimal::mul(text, "0"), None);
        assert_eq!(decimal::rem("1", text), None);
        assert_eq!(decimal::negate(text), None);
        assert_eq!(decimal::abs(text), None);
        assert_eq!(decimal::try_to_float(text), None);
        assert_eq!(decimal::truncate_to_i64(text), None);
        assert_eq!(decimal::quantize(RoundingMode::Down, 0, text), None);
        assert_eq!(decimal::divide(RoundingMode::Down, 0, text, "1"), None);
        assert!(!decimal::is_zero(text));
    }
}

#[test]
fn an_exact_answer_past_the_digit_limit_is_refused_as_an_operand_is() {
    let limit = 4096;
    let at = nines(limit);
    assert_eq!(
        decimal::add(&nines(limit - 1), "1"),
        Some(format!("1{}", "0".repeat(limit - 1)))
    );
    assert_eq!(decimal::add(&at, "1"), None);
    assert_eq!(decimal::add(&at, "0.5"), None);
    assert_eq!(decimal::sub(&at, "-1"), None);
    let half = nines(limit / 2);
    assert_eq!(decimal::mul(&half, &half).map(|p| p.len()), Some(limit));
    assert_eq!(decimal::mul(&half, &nines(limit / 2 + 1)), None);
    assert_eq!(decimal::divide(RoundingMode::Down, 0, &at, "0.1"), None);
    // A remainder and a rounding are no longer than what they came from.
    let long_scale = format!("1.{}", nines(limit - 1));
    assert!(decimal::rem(&at, &long_scale).is_some());
    let below_one = format!("0.{}", nines(limit - 1));
    assert_eq!(
        decimal::quantize(RoundingMode::HalfUp, 0, &below_one).as_deref(),
        Some("1")
    );
}

#[test]
fn a_decimal_of_any_length_is_refused_and_does_not_panic() {
    // A formatting width is at most 65,535, and the aligned digits were padded
    // through one: a longer decimal beside a short one panicked.
    let long = nines(70_000);
    assert_eq!(decimal::compare(&long, "1"), None);
    assert_eq!(decimal::add(&long, "1"), None);
    assert_eq!(decimal::sub("1", &long), None);
    assert_eq!(decimal::mul(&long, &long), None);
    let cell = Cell::Decimal(long.clone());
    assert_eq!(cell.compare(&Cell::Int(1)), None);
    assert_eq!(cell.token(), format!("m:{long}"));
    assert_eq!(Cell::decimal(&long), None);
}

#[test]
fn a_decimal_sum_is_held_to_the_digit_limit_as_its_answer_and_not_on_the_way() {
    let of = |cells: &[&str]| {
        let cells: Vec<Cell> = cells.iter().map(|t| Cell::Decimal(t.to_string())).collect();
        Column::of_cells("m", ColumnType::Decimal, &cells).expect("a decimal column")
    };
    let at = nines(4096);
    let answer = Cell::Decimal(format!("{}8", nines(4095)));
    for cells in [
        [at.as_str(), "1", "-2"],
        [at.as_str(), "-2", "1"],
        ["1", at.as_str(), "-2"],
        ["-2", "1", at.as_str()],
    ] {
        assert_eq!(of(&cells).aggregate(AggFn::Sum), Ok(answer.clone()));
    }
    match of(&[at.as_str(), "1"]).aggregate(AggFn::Sum) {
        Err(AggregateError::AggregateOverflow(m)) => {
            assert!(m.contains("4096") && m.len() < 200, "{m}")
        }
        other => panic!(
            "a total past the limit is an overflow, got {}",
            other.is_ok()
        ),
    }
    let past = nines(4097);
    let stored = of(&["1", past.as_str()]);
    for agg in [
        AggFn::Sum,
        AggFn::Mean,
        AggFn::Min,
        AggFn::Max,
        AggFn::Count,
        AggFn::CountDistinct,
        AggFn::First,
        AggFn::Median,
    ] {
        match stored.aggregate(agg) {
            Err(AggregateError::CellOutsideType { cell, .. }) => {
                assert!(cell.contains("4096") && cell.len() < 200, "{cell}")
            }
            other => panic!("{agg:?} over a cell past the limit: {}", other.is_ok()),
        }
    }
    let table = Table {
        schema: vec![Field::create("m", ColumnType::Decimal)],
        columns: vec![stored],
    };
    let encoded = try_encode(&DataSource::Embedded(table));
    let text = format!(
        "{{\"columns\":{{\"m\":{{\"validity\":[true],\"values\":[\"{past}\"]}}}},\"schema\":[{{\"name\":\"m\",\"type\":\"decimal\"}}]}}"
    );
    for refused in [encoded.map(|_| ()), decode(&text).map(|_| ())] {
        match refused {
            Err(ColumnError::MalformedShape(m)) => {
                assert!(m.contains("4096") && m.len() < 200, "{m}")
            }
            other => panic!("past the limit is a shape refusal, got {}", other.is_ok()),
        }
    }
}

// ─── the chain ──────────────────────────────────────────────────────────────

#[test]
fn a_full_anchor_takes_no_record_and_a_walk_to_it_refuses_rather_than_wraps() {
    let full = Anchor {
        prev_hash: chain::GENESIS.to_string(),
        seq: u64::MAX,
    };
    assert_eq!(chain::try_append(&full, "{}", "{}"), None);

    // The record at u64::MAX - 1 hangs; the anchor after it is full.
    let last = Anchor {
        prev_hash: chain::GENESIS.to_string(),
        seq: u64::MAX - 1,
    };
    let (record, next) = chain::try_append(&last, "{}", "{}").expect("the last record hangs");
    assert_eq!(next.seq, u64::MAX);
    assert_eq!(chain::walk(&last, &[record]), Ok(next));

    // A record AT u64::MAX, linked and hashed as a write would have made it, has
    // no anchor after it: the walk refuses it, by name, and never wraps to 0.
    let at_max = chain::ChainRecord {
        seq: u64::MAX,
        actor: "{}".to_string(),
        op: "{}".to_string(),
        prev_hash: chain::GENESIS.to_string(),
        hash: chain::link(chain::GENESIS, &chain::payload(u64::MAX, "{}", "{}")),
    };
    let refused = chain::walk(&full, &[at_max]).expect_err("no anchor follows u64::MAX");
    assert_eq!(refused.reason, BreakReason::SequenceExhausted);
    assert_eq!(refused.index, 0);
}

// ─── the DAG's parent ids ───────────────────────────────────────────────────

/// A loaded, unverified DAG holding nodes under ids no hash wrote.
fn loaded(ids: &[&str]) -> Dag<String> {
    Dag::from_nodes(
        ids.iter()
            .map(|id| DagNode {
                id: id.to_string(),
                parents: vec![],
                actor: human("a"),
                op: "{}".to_string(),
            })
            .collect(),
    )
}

#[test]
fn a_parent_id_carrying_the_bar_splices_into_another_nodes_pre_image() {
    // The pre-image is the sorted parents joined by "," + "|" + actor + "|" + op.
    // Two comma-free parent ids, one holding a "|", sort and join to
    // `!|{"kind":"human","id":"x"}`: the cut after the parents moves to the "|"
    // inside the first, the join's comma rebuilds an actor's text after it, and
    // a one-parent node by that actor shares the id.
    let first = "!|{\"kind\":\"human\"".to_string();
    let second = "\"id\":\"x\"}".to_string();
    let writer = human("y");
    let op = "op";
    let spliced = node_id(&[first.clone(), second.clone()], &writer, op);
    let other = node_id(
        &["!".to_string()],
        &human("x"),
        &format!("{}|{op}", chain::encode_actor(&writer)),
    );
    assert_eq!(spliced, other, "two node descriptions, one id");

    // So a write naming such a parent is refused for what it is, before it is
    // looked up, exactly as a comma-bearing one is.
    let mut dag = loaded(&["!", &first, &second]);
    assert_eq!(
        dag.append_on(
            writer.clone(),
            op.to_string(),
            vec![second.clone(), first.clone()]
        ),
        Err(AppendFault::PipeInParentId(first.clone()))
    );
    assert_eq!(
        dag.merge_all(writer.clone(), op.to_string(), vec![second, first.clone()]),
        Err(AppendFault::PipeInParentId(first))
    );
    assert_eq!(
        dag.append_on(writer.clone(), op.to_string(), vec!["p|q".to_string()]),
        Err(AppendFault::PipeInParentId("p|q".to_string()))
    );
    assert_eq!(
        AppendFault::PipeInParentId("p|q".to_string()).encode(),
        "{\"$type\":\"pipeInParentId\",\"parentId\":\"p|q\"}"
    );
    // The comma's refusal keeps its place: judged first, as before.
    assert_eq!(
        dag.append_on(writer, op.to_string(), vec!["p,q|r".to_string()]),
        Err(AppendFault::CommaInParentId("p,q|r".to_string()))
    );
}

// ─── the cycle ──────────────────────────────────────────────────────────────

#[test]
fn a_node_that_is_its_own_parent_is_refused_and_a_cycle_has_a_reason_of_its_own() {
    // Under SHA-256 nobody can compute a cycle whose ids recompute, so the
    // public walk names the id. `Cyclic` is what is left when every id does
    // recompute; the crate's own tests reach it under `hash::fnv1a`.
    let id = "f2011e42".to_string();
    let actor = human("x");
    let op = "{\"kind\":\"inc\",\"n\":903751366}".to_string();
    let recomputed = node_id(std::slice::from_ref(&id), &actor, &op);
    let dag = Dag::from_nodes(vec![DagNode {
        id: id.clone(),
        parents: vec![id.clone()],
        actor,
        op,
    }]);
    assert_eq!(
        dag.first_break(),
        Some(DagBreak {
            node: id.clone(),
            reason: DagBreakReason::ContentIdMismatch,
            expected: recomputed,
            got: id,
        })
    );
    assert_eq!(DagBreakReason::Cyclic.as_str(), "cyclic history");
}
