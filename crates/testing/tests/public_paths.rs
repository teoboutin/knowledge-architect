//! Every public path of this crate, per `design@knowledge-architect@api-facade`. Removing a name
//! breaks the build of this file. The changelog told authors of extensions to import each of them
//! from here.

#![allow(unused_imports)]

use knowledge_architect_testing::{foundation, run_with, Phase, Report, Stop, Structure, CHECKS};

/// `Stop` and `Phase` are the types of `model`, so a value from either crate fits the other.
#[test]
fn a_type_the_model_crate_holds_is_one_type_across_the_crates() {
    fn stop(s: Stop) -> knowledge_architect_model::foundation::Stop {
        s
    }
    fn phase(p: Phase) -> knowledge_architect_model::foundation::Phase {
        p
    }
    let _ = (stop, phase);
}
