# Build the oracle from a patched copy of the pristine upstream tree.
# The C Borg is never built (GOALS D12). T1.1 supplies upstream's test
# frontend; T1.3 adds the oracle's own headless frontend.
#
#   cmake -S engine -B build/oracle -DCMAKE_BUILD_TYPE=Release
#   cmake --build build/oracle
#   cmake -S engine -B build/upstream -DORACLE_HARNESS=OFF
cmake_minimum_required(VERSION 3.13)
project(angband-oracle C)

set(ENGINE "${CMAKE_CURRENT_SOURCE_DIR}")
set(TREE "${CMAKE_BINARY_DIR}/tree")
option(ORACLE_HARNESS "Build the deterministic -moracle frontend and hooks" ON)
option(ORACLE_UPSTREAM_TESTS "Build and run upstream tests without the C Borg" OFF)

# Remake the patched copy whenever an input changes. apply-patches.sh refuses
# to overwrite an existing destination, so configuration starts clean.
file(GLOB PATCHES "${ENGINE}/patches/*.patch")
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS
    ${PATCHES} "${ENGINE}/UPSTREAM" "${ENGINE}/apply-patches.sh")
file(REMOVE_RECURSE "${TREE}")
execute_process(COMMAND "${ENGINE}/apply-patches.sh" "${TREE}"
    RESULT_VARIABLE PATCHED)
if(NOT PATCHED EQUAL 0)
    message(FATAL_ERROR "engine/apply-patches.sh failed")
endif()

include("${ENGINE}/sources.cmake")
list(TRANSFORM ANGBAND_CORE_SOURCES PREPEND "${TREE}/")
foreach(SOURCE IN LISTS ANGBAND_CORE_SOURCES)
    if(NOT EXISTS "${SOURCE}")
        message(FATAL_ERROR "missing oracle source: ${SOURCE}")
    endif()
endforeach()

set(ORACLE_FRONTENDS
    "${TREE}/src/main.c"
    "${TREE}/src/main-test.c")
if(ORACLE_HARNESS)
    list(APPEND ORACLE_FRONTENDS
        "${ENGINE}/frontend/main-oracle.c"
        "${ENGINE}/frontend/synthetic-build.c"
        "${ENGINE}/frontend/vec_cave.c"
        "${ENGINE}/frontend/vec_data.c"
        "${ENGINE}/frontend/vec_obj.c"
        "${ENGINE}/frontend/vec_character.c"
        "${ENGINE}/frontend/vec_player.c"
        "${ENGINE}/frontend/vec_mon.c"
        "${ENGINE}/frontend/vec_z.c"
        "${ENGINE}/frontend/dump_data.c")
    find_package(OpenSSL REQUIRED COMPONENTS Crypto)
    file(STRINGS "${ENGINE}/UPSTREAM" SYNTHETIC_PIN_LINE REGEX "^commit=")
    string(REPLACE "commit=" "" SYNTHETIC_PIN "${SYNTHETIC_PIN_LINE}")
endif()

set(CMAKE_RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/game")
add_executable(angband ${ANGBAND_CORE_SOURCES} ${ORACLE_FRONTENDS})
set_target_properties(angband PROPERTIES C_STANDARD 99 C_EXTENSIONS ON)
target_compile_options(angband PRIVATE
    -Wall -Wextra -pedantic -Wno-unused-parameter)
target_include_directories(angband PRIVATE "${TREE}/src")
target_compile_definitions(angband PRIVATE
    USE_TEST
    DEFAULT_CONFIG_PATH="./lib/"
    DEFAULT_LIB_PATH="./lib/"
    DEFAULT_DATA_PATH="./lib/")
if(ORACLE_HARNESS)
    # BORG_HARNESS is the inherited patches' guard.  It does not select or
    # compile a Borg; USE_ORACLE selects only this frontend and its input hook.
    target_compile_definitions(angband PRIVATE
        BORG_HARNESS USE_ORACLE SYNTHETIC_ENGINE_PIN="${SYNTHETIC_PIN}")
    target_include_directories(angband PRIVATE "${ENGINE}/frontend")
    target_link_libraries(angband PRIVATE OpenSSL::Crypto)
endif()
if(UNIX)
    target_link_libraries(angband PRIVATE m)
endif()

# Ship upstream's data beside the executable, without build-system byproducts.
add_custom_target(game_lib ALL
    COMMAND "${CMAKE_COMMAND}" -P
        "${TREE}/src/cmake/scripts/copy_with_exclude.cmake" --
        "${CMAKE_BINARY_DIR}/game" "${TREE}/lib"
        Makefile .deps .gitignore
    VERBATIM)

if(ORACLE_UPSTREAM_TESTS)
    include("${ENGINE}/upstream-tests.cmake")
endif()
