//! High-score record (`score.h:49-64`). Every field is a fixed ASCII byte array.

use super::misc::StrBuf;

pub const MAX_HISCORES: usize = 100;
pub const WINNING_HOW: &str = "Ripe Old Age";

/// `struct high_score` (`score.h:49-64`). Its declared fields encode 126 bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HighScore {
    pub what: StrBuf<8>,
    pub pts: StrBuf<10>,
    pub gold: StrBuf<10>,
    pub turns: StrBuf<10>,
    pub day: StrBuf<10>,
    pub who: StrBuf<16>,
    pub uid: StrBuf<8>,
    pub p_r: StrBuf<3>,
    pub p_c: StrBuf<3>,
    pub cur_lev: StrBuf<4>,
    pub cur_dun: StrBuf<4>,
    pub max_lev: StrBuf<4>,
    pub max_dun: StrBuf<4>,
    pub how: StrBuf<32>,
}
