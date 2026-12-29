//! 原样预编辑与原样提交的一致性、无副作用及光标回归。
mod basic;
mod learner;
mod zhuyin;

use crate::Engine;
use crate::engine::learning::MutedLearner;
use crate::engine::tests::MemoryMeter;
use learner::ObservedLearner;
use std::sync::{Arc, Mutex};

fn assert_raw(engine: &mut Engine, text: &str, cursor_bytes: usize) {
    let learned = Arc::new(Mutex::new(Vec::new()));
    let metered = Arc::new(Mutex::new(Vec::new()));
    engine.learner = MutedLearner::new(Box::new(ObservedLearner(learned.clone())));
    engine.meter = Box::new(MemoryMeter(metered.clone()));
    let composition = engine.composition().clone();
    let aux = engine.aux_code.clone();
    let history = engine.history.text().to_owned();
    let last_query = engine.last_query.borrow().clone();
    let displayed = engine.displayed.clone();
    let correction = engine.correction_cache.borrow().clone();
    let recent = engine.recent_commits.len();
    let commit_sequence = engine.commit_sequence;
    for _ in 0..3 {
        let raw = engine.raw_preedit();
        assert_eq!(raw.text, text);
        assert_eq!(raw.cursor_bytes, cursor_bytes);
        assert!(raw.text.is_char_boundary(raw.cursor_bytes));
        assert_eq!(engine.composition(), &composition);
        assert_eq!(engine.aux_code, aux);
        assert_eq!(engine.history.text(), history);
        assert_eq!(*engine.last_query.borrow(), last_query);
        assert_eq!(engine.displayed, displayed);
        assert_eq!(*engine.correction_cache.borrow(), correction);
        assert_eq!(engine.recent_commits.len(), recent);
        assert_eq!(engine.commit_sequence, commit_sequence);
        assert!(learned.lock().unwrap().is_empty());
        assert!(metered.lock().unwrap().is_empty());
    }
    assert_eq!(engine.take_raw(), text);
    assert!(engine.composition().is_empty());
    assert_eq!(metered.lock().unwrap().len(), usize::from(!text.is_empty()));
}
