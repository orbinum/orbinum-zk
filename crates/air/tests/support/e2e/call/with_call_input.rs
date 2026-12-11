//! `with_call_input`: the call row (`R_CALL`) recomputed from `input`.

use orbinum_zk_air::unshield::R_CALL;
use orbinum_zk_primitives::F;
use p3_matrix::dense::RowMajorMatrix;

use super::with_input::with_input;

pub fn with_call_input(trace: &mut RowMajorMatrix<F>, input: [F; orbinum_zk_air::common::WIDTH]) {
    with_input(trace, R_CALL, input);
}
