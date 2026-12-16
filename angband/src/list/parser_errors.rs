//!
//! \file list-parser-errors.h
//! \brief Parse errors and descriptions
//!
//!
//! The `PARSE_ERROR` entries and their argument order match the C at the pin.
//! The index constants use the C consumer's prefix and any fixed offset.

/// Number of `PARSE_ERROR` entries in `list-parser-errors.h`.
pub const PARSE_ERROR_COUNT: usize = 65;

/// Invoke a macro on every C entry, in file order and with the same arguments.
#[macro_export]
macro_rules! list_parser_errors_entries {
    ($m:ident) => {
        $m!(NONE, "(none)");
        $m!(BAD_EXPRESSION_STRING, "bad expression string");
        $m!(ELEMENT_NAME_MISMATCH, "element name mismatch");
        $m!(FIELD_TOO_LONG, "field too long");
        $m!(GENERIC, "generic error");
        $m!(INTERNAL, "internal error");
        $m!(INVALID_ALLOCATION, "invalid allocation");
        $m!(INVALID_COLOR, "invalid colour");
        $m!(INVALID_DICE, "invalid dice");
        $m!(INVALID_EFFECT, "invalid effect");
        $m!(INVALID_EXPRESSION, "invalid expression");
        $m!(INVALID_FLAG, "invalid flag");
        $m!(INVALID_ID_TYPE, "invalid object property id type");
        $m!(INVALID_ITEM_NUMBER, "invalid item number");
        $m!(INVALID_ITERATE, "invalid power calculation iterate");
        $m!(INVALID_LIGHTING, "invalid lighting");
        $m!(INVALID_MESSAGE, "invalid message");
        $m!(INVALID_MONSTER_BASE, "invalid monster base");
        $m!(INVALID_MONSTER, "invalid monster race");
        $m!(INVALID_MONSTER_ROLE, "invalid monster group role");
        $m!(INVALID_OBJ_PROP_CODE, "invalid object property code");
        $m!(INVALID_OPTION, "invalid option");
        $m!(INVALID_OPERATION, "invalid power calculation operation");
        $m!(INVALID_PLAY_PROP_CODE, "invalid player property code");
        $m!(INVALID_PROPERTY, "invalid object property type");
        $m!(INVALID_SLAY, "invalid slay");
        $m!(INVALID_SPELL_FREQ, "invalid spell frequency");
        $m!(INVALID_SPELL_NAME, "invalid spell name");
        $m!(INVALID_SPELL_STAT, "invalid spell stat");
        $m!(INVALID_SUBTYPE, "invalid object property subtype");
        $m!(INVALID_VALUE, "invalid value");
        $m!(MISSING_BLOW_EFF_TYPE, "missing blow effect type");
        $m!(MISSING_FIELD, "missing field");
        $m!(MISSING_OBJ_PROP_TYPE, "missing object property type");
        $m!(MISSING_PLAY_PROP_TYPE, "missing player property type");
        $m!(MISSING_RECORD_HEADER, "missing record header");
        $m!(NO_ARTIFACT_NAME, "artifact name not found");
        $m!(NO_BUILDER_FOUND, "no builder found");
        $m!(NO_FILE_FOUND, "no file found");
        $m!(NO_KIND_FOR_EGO_TYPE, "no kind for ego type");
        $m!(NO_KIND_FOUND, "no kind found");
        $m!(NO_ROOM_FOUND, "no room found");
        $m!(NON_SEQUENTIAL_RECORDS, "non-sequential records");
        $m!(NOT_NUMBER, "not a number");
        $m!(NOT_RANDOM, "not random");
        $m!(NOT_SPECIAL_ARTIFACT, "not a special artifact");
        $m!(NOT_UTF8, "invalid UTF-8 or null");
        $m!(OBSOLETE_FILE, "obsolete file");
        $m!(OUT_OF_BOUNDS, "out of bounds");
        $m!(OUT_OF_MEMORY, "out of memory");
        $m!(REPEATED_DIRECTIVE, "directive used more than once");
        $m!(TOO_FEW_ENTRIES, "too few entries");
        $m!(TOO_MANY_ENTRIES, "too many entries");
        $m!(UNBOUND_EXPRESSION, "unbound expression");
        $m!(UNDEFINED_DIRECTIVE, "undefined directive");
        $m!(UNRECOGNISED_BLOW, "unrecognized blow");
        $m!(UNRECOGNISED_BRAND, "unrecognized brand");
        $m!(UNRECOGNISED_SLAY, "unrecognized slay");
        $m!(UNRECOGNISED_CURSE, "unrecognized curse");
        $m!(UNRECOGNISED_TRAP, "unrecognized trap");
        $m!(UNRECOGNISED_TVAL, "unrecognized tval");
        $m!(UNRECOGNISED_SVAL, "unrecognized sval");
        $m!(UNRECOGNISED_PARAMETER, "unrecognized parameter");
        $m!(VAULT_TOO_BIG, "vault too big");
        $m!(VAULT_DESC_WRONG_LENGTH, "bad vault description line length");
    };
}

/// C `PARSE_ERROR` value 0 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_NONE: i32 = 0;
/// C `PARSE_ERROR` value 1 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_BAD_EXPRESSION_STRING: i32 = 1;
/// C `PARSE_ERROR` value 2 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_ELEMENT_NAME_MISMATCH: i32 = 2;
/// C `PARSE_ERROR` value 3 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_FIELD_TOO_LONG: i32 = 3;
/// C `PARSE_ERROR` value 4 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_GENERIC: i32 = 4;
/// C `PARSE_ERROR` value 5 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INTERNAL: i32 = 5;
/// C `PARSE_ERROR` value 6 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_ALLOCATION: i32 = 6;
/// C `PARSE_ERROR` value 7 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_COLOR: i32 = 7;
/// C `PARSE_ERROR` value 8 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_DICE: i32 = 8;
/// C `PARSE_ERROR` value 9 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_EFFECT: i32 = 9;
/// C `PARSE_ERROR` value 10 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_EXPRESSION: i32 = 10;
/// C `PARSE_ERROR` value 11 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_FLAG: i32 = 11;
/// C `PARSE_ERROR` value 12 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_ID_TYPE: i32 = 12;
/// C `PARSE_ERROR` value 13 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_ITEM_NUMBER: i32 = 13;
/// C `PARSE_ERROR` value 14 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_ITERATE: i32 = 14;
/// C `PARSE_ERROR` value 15 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_LIGHTING: i32 = 15;
/// C `PARSE_ERROR` value 16 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_MESSAGE: i32 = 16;
/// C `PARSE_ERROR` value 17 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_MONSTER_BASE: i32 = 17;
/// C `PARSE_ERROR` value 18 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_MONSTER: i32 = 18;
/// C `PARSE_ERROR` value 19 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_MONSTER_ROLE: i32 = 19;
/// C `PARSE_ERROR` value 20 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_OBJ_PROP_CODE: i32 = 20;
/// C `PARSE_ERROR` value 21 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_OPTION: i32 = 21;
/// C `PARSE_ERROR` value 22 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_OPERATION: i32 = 22;
/// C `PARSE_ERROR` value 23 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_PLAY_PROP_CODE: i32 = 23;
/// C `PARSE_ERROR` value 24 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_PROPERTY: i32 = 24;
/// C `PARSE_ERROR` value 25 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_SLAY: i32 = 25;
/// C `PARSE_ERROR` value 26 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_SPELL_FREQ: i32 = 26;
/// C `PARSE_ERROR` value 27 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_SPELL_NAME: i32 = 27;
/// C `PARSE_ERROR` value 28 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_SPELL_STAT: i32 = 28;
/// C `PARSE_ERROR` value 29 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_SUBTYPE: i32 = 29;
/// C `PARSE_ERROR` value 30 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_INVALID_VALUE: i32 = 30;
/// C `PARSE_ERROR` value 31 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_MISSING_BLOW_EFF_TYPE: i32 = 31;
/// C `PARSE_ERROR` value 32 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_MISSING_FIELD: i32 = 32;
/// C `PARSE_ERROR` value 33 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_MISSING_OBJ_PROP_TYPE: i32 = 33;
/// C `PARSE_ERROR` value 34 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_MISSING_PLAY_PROP_TYPE: i32 = 34;
/// C `PARSE_ERROR` value 35 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_MISSING_RECORD_HEADER: i32 = 35;
/// C `PARSE_ERROR` value 36 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_NO_ARTIFACT_NAME: i32 = 36;
/// C `PARSE_ERROR` value 37 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_NO_BUILDER_FOUND: i32 = 37;
/// C `PARSE_ERROR` value 38 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_NO_FILE_FOUND: i32 = 38;
/// C `PARSE_ERROR` value 39 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_NO_KIND_FOR_EGO_TYPE: i32 = 39;
/// C `PARSE_ERROR` value 40 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_NO_KIND_FOUND: i32 = 40;
/// C `PARSE_ERROR` value 41 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_NO_ROOM_FOUND: i32 = 41;
/// C `PARSE_ERROR` value 42 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_NON_SEQUENTIAL_RECORDS: i32 = 42;
/// C `PARSE_ERROR` value 43 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_NOT_NUMBER: i32 = 43;
/// C `PARSE_ERROR` value 44 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_NOT_RANDOM: i32 = 44;
/// C `PARSE_ERROR` value 45 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_NOT_SPECIAL_ARTIFACT: i32 = 45;
/// C `PARSE_ERROR` value 46 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_NOT_UTF8: i32 = 46;
/// C `PARSE_ERROR` value 47 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_OBSOLETE_FILE: i32 = 47;
/// C `PARSE_ERROR` value 48 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_OUT_OF_BOUNDS: i32 = 48;
/// C `PARSE_ERROR` value 49 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_OUT_OF_MEMORY: i32 = 49;
/// C `PARSE_ERROR` value 50 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_REPEATED_DIRECTIVE: i32 = 50;
/// C `PARSE_ERROR` value 51 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_TOO_FEW_ENTRIES: i32 = 51;
/// C `PARSE_ERROR` value 52 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_TOO_MANY_ENTRIES: i32 = 52;
/// C `PARSE_ERROR` value 53 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_UNBOUND_EXPRESSION: i32 = 53;
/// C `PARSE_ERROR` value 54 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_UNDEFINED_DIRECTIVE: i32 = 54;
/// C `PARSE_ERROR` value 55 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_UNRECOGNISED_BLOW: i32 = 55;
/// C `PARSE_ERROR` value 56 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_UNRECOGNISED_BRAND: i32 = 56;
/// C `PARSE_ERROR` value 57 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_UNRECOGNISED_SLAY: i32 = 57;
/// C `PARSE_ERROR` value 58 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_UNRECOGNISED_CURSE: i32 = 58;
/// C `PARSE_ERROR` value 59 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_UNRECOGNISED_TRAP: i32 = 59;
/// C `PARSE_ERROR` value 60 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_UNRECOGNISED_TVAL: i32 = 60;
/// C `PARSE_ERROR` value 61 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_UNRECOGNISED_SVAL: i32 = 61;
/// C `PARSE_ERROR` value 62 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_UNRECOGNISED_PARAMETER: i32 = 62;
/// C `PARSE_ERROR` value 63 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_VAULT_TOO_BIG: i32 = 63;
/// C `PARSE_ERROR` value 64 from `list-parser-errors.h` (including any enum prefix).
pub const PARSE_ERROR_VAULT_DESC_WRONG_LENGTH: i32 = 64;
pub const PARSE_ERROR_MAX: i32 = 65;
