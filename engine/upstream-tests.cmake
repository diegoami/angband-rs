# Upstream's unit-test inventory and runner protocol at the pinned tree, adapted
# to the wrapper's patched copy and Borg-free ANGBAND_CORE_SOURCES. Included only
# when ORACLE_UPSTREAM_TESTS=ON. No source beneath engine/angband is modified.

set(ORACLE_TEST_CASE_SOURCES
    artifact/name.c
    cave/find.c
    cave/scatter.c
    command/lookup.c
    effects/chain.c
    effects/destruction.c
    effects/earthquake.c
    effects/info.c
    game/basic.c
    game/mage.c
    game/status.c
    message/message.c
    monster/attack.c
    monster/desc.c
    monster/monster.c
    object/alloc.c
    object/attack.c
    object/info.c
    object/pile.c
    object/slays.c
    object/util.c
    parse/a-info.c
    parse/blowe.c
    parse/blowm.c
    parse/body.c
    parse/brand.c
    parse/c-info.c
    parse/curse.c
    parse/e-info.c
    parse/f-info.c
    parse/flavor.c
    parse/graphics.c
    parse/h-info.c
    parse/hints.c
    parse/k-info.c
    parse/lore.c
    parse/mbase.c
    parse/mspell.c
    parse/names.c
    parse/objact.c
    parse/objbase.c
    parse/objprop.c
    parse/p-info.c
    parse/pain.c
    parse/parse.c
    parse/partrap.c
    parse/pit.c
    parse/pprop.c
    parse/proj.c
    parse/ptimed.c
    parse/r-info.c
    parse/readstore.c
    parse/realm.c
    parse/shape.c
    parse/slay.c
    parse/ui_knowledge.c
    parse/v-info.c
    parse/world.c
    parse/z-info.c
    player/birth.c
    player/calc-inventory.c
    player/combine-pack.c
    player/digging.c
    player/history.c
    player/inven-carry-num.c
    player/inven-wield.c
    player/pathfind.c
    player/playerstat.c
    player/pscore.c
    player/timed.c
    player/util.c
    trivial/trivial.c
    z-bitflag/bitflag.c
    z-dice/dice.c
    z-expression/expression.c
    z-file/filename-index.c
    z-file/path-normalize.c
    z-quark/quark.c
    z-queue/qp.c
    z-textblock/textblock.c
    z-util/guard.c
    z-util/meanvar.c
    z-util/rational.c
    z-util/util.c
    z-virt/mem.c
    z-virt/string.c
)

set(ORACLE_TEST_DEFINITIONS
    USE_TEST
    DEFAULT_CONFIG_PATH="./lib/"
    DEFAULT_LIB_PATH="./lib/"
    DEFAULT_DATA_PATH="./lib/"
)

# Object libraries mirror upstream's MyCoreLib/MyUnitTestLib composition, but
# use the wrapper's explicit core list: src/borg is not present and ALLOW_BORG is
# never defined.
add_library(oracle-test-core OBJECT EXCLUDE_FROM_ALL ${ANGBAND_CORE_SOURCES})
set_target_properties(oracle-test-core PROPERTIES C_STANDARD 99 C_EXTENSIONS ON)
target_include_directories(oracle-test-core PRIVATE "${TREE}/src")
target_compile_definitions(oracle-test-core PRIVATE ${ORACLE_TEST_DEFINITIONS})
target_compile_options(oracle-test-core PRIVATE
    -Wall -Wextra -pedantic -Wno-unused-parameter)

add_library(oracle-test-framework OBJECT EXCLUDE_FROM_ALL
    "${TREE}/src/tests/test-utils.c"
    "${TREE}/src/tests/unit-test.c"
)
set_target_properties(oracle-test-framework PROPERTIES C_STANDARD 99 C_EXTENSIONS ON)
target_include_directories(oracle-test-framework PRIVATE "${TREE}/src")
target_compile_definitions(oracle-test-framework PRIVATE ${ORACLE_TEST_DEFINITIONS})
target_compile_options(oracle-test-framework PRIVATE
    -Wall -Wextra -pedantic -Wno-unused-parameter)

set(UNIT_ROOT "${CMAKE_BINARY_DIR}/unit-tests")
set(ORACLE_TEST_TARGETS)
foreach(TEST_SOURCE IN LISTS ORACLE_TEST_CASE_SOURCES)
    string(REGEX REPLACE "/[^/]*$" "" TEST_DIRECTORY "${TEST_SOURCE}")
    string(REGEX REPLACE "\.[^\./]*$" "" TEST_PATH "${TEST_SOURCE}")
    string(REGEX REPLACE "^.*/" "" TEST_FILE "${TEST_PATH}")
    if(TEST_FILE STREQUAL "")
        message(FATAL_ERROR "misconfigured upstream test source: ${TEST_SOURCE}")
    endif()
    string(REGEX REPLACE "/" "-" TEST_TARGET "oracle-test-${TEST_PATH}")
    # src/tests/run-tests (the Perl runner used by the autotools build) finds
    # executable files at depth two: UNIT_ROOT/group/name, with no extra
    # basename directory between them.
    set(TEST_OUTPUT "${UNIT_ROOT}/${TEST_DIRECTORY}")
    file(MAKE_DIRECTORY "${UNIT_ROOT}/${TEST_DIRECTORY}")
    add_executable("${TEST_TARGET}" EXCLUDE_FROM_ALL
        "${TREE}/src/tests/${TEST_SOURCE}"
        $<TARGET_OBJECTS:oracle-test-framework>
        $<TARGET_OBJECTS:oracle-test-core>
    )
    set_target_properties("${TEST_TARGET}" PROPERTIES
        C_STANDARD 99
        C_EXTENSIONS ON
        OUTPUT_NAME "${TEST_FILE}"
        RUNTIME_OUTPUT_DIRECTORY "${TEST_OUTPUT}"
    )
    target_include_directories("${TEST_TARGET}" PRIVATE
        "${TREE}/src"
        "${TREE}/src/tests"
    )
    target_compile_definitions("${TEST_TARGET}" PRIVATE ${ORACLE_TEST_DEFINITIONS})
    target_compile_options("${TEST_TARGET}" PRIVATE
        -Wall -Wextra -pedantic -Wno-unused-parameter)
    target_link_libraries("${TEST_TARGET}" PRIVATE m)
    list(APPEND ORACLE_TEST_TARGETS "${TEST_TARGET}")
endforeach()

# The Perl runner discovers executable suites beneath its own directory. Keeping
# run-tests at UNIT_ROOT and executables at UNIT_ROOT/group/name preserves that
# protocol without asking it to execute the game or unrelated build tools.
add_custom_command(OUTPUT "${UNIT_ROOT}/run-tests"
    COMMAND "${CMAKE_COMMAND}" -E make_directory "${UNIT_ROOT}"
    COMMAND "${CMAKE_COMMAND}" -E copy
        "${TREE}/src/tests/run-tests" "${UNIT_ROOT}/run-tests"
    DEPENDS "${TREE}/src/tests/run-tests"
    VERBATIM)
add_custom_target(oracle-copy-test-runner DEPENDS "${UNIT_ROOT}/run-tests")
add_custom_target(allunittests
    COMMAND "${UNIT_ROOT}/run-tests" --no-color
    WORKING_DIRECTORY "${CMAKE_BINARY_DIR}/game"
    VERBATIM)
add_dependencies(allunittests oracle-copy-test-runner game_lib ${ORACLE_TEST_TARGETS})

# Upstream's five end-to-end inputs use its own run-tests shell script beside the
# patched test-enabled game. The ordinary oracle binary already includes main-test.
add_custom_command(TARGET angband POST_BUILD
    COMMAND "${CMAKE_COMMAND}" -E copy_directory
        "${TREE}/tests" "${CMAKE_BINARY_DIR}/game/tests"
    COMMAND "${CMAKE_COMMAND}" -E copy
        "${TREE}/run-tests" "${CMAKE_BINARY_DIR}/game/run-tests"
    COMMAND "${CMAKE_COMMAND}" -E copy
        "${TREE}/tests/run-test" "${CMAKE_BINARY_DIR}/game/tests/run-test"
    VERBATIM)
add_custom_target(oracle-frontend-tests
    COMMAND "${CMAKE_BINARY_DIR}/game/run-tests" "${CMAKE_BINARY_DIR}/game/angband"
    WORKING_DIRECTORY "${CMAKE_BINARY_DIR}/game"
    VERBATIM)
add_dependencies(oracle-frontend-tests angband game_lib)

add_custom_target(alltests)
add_dependencies(alltests allunittests oracle-frontend-tests)
