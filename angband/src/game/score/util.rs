#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Check that a high score record can be used without triggering undefined
/// behavior or failures in integer parsing.
///
/// \param s points to the score record to check.
/// \return true if the record is valid.  Otherwise, return false.
/// Port of `src/score-util.c:highscore_valid:95-188`.
pub fn highscore_valid(s: Option<&crate::types::score::HighScore>) -> bool {
    todo!()
}
/// Force an array of high scores to all be valid and in the proper order.
///
/// \param scores is the array of high scores.
/// \param sz is the number of high scores in scores.  It may be zero.
/// \return true if the contents of scores were modified due to irregularities.
/// Otherwise, return false.
/// Port of `src/score-util.c:highscore_regularize:199-262`.
pub fn highscore_regularize(
    scores: Option<&mut crate::types::score::HighScore>,
    sz: usize,
) -> bool {
    todo!()
}
/// Determine where a new score would be placed.
///
/// \param entry points to the new score which is valid and not empty.
/// \param scores is an array of sz valid score records, sorted from best to
/// worst with any empty records at the end.
/// \param sz is the number of score records scores holds.  sz must be positive.
/// \return the index in scores, zero to sz - 1, where *entry belongs.  Zero
/// is best, and the last entry can always be overwritten, even if its score
/// is better than that of *entry.
/// Port of `src/score-util.c:highscore_where:276-322`.
pub fn highscore_where(
    entry: Option<&crate::types::score::HighScore>,
    scores: Option<&crate::types::score::HighScore>,
    sz: usize,
) -> usize {
    todo!()
}
// END GENERATED SIGNATURE STUBS
