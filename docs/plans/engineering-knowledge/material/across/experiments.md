# Fieldkit trials

The runner and outputs from the verification investigation. Local paths are abbreviated.

## out-A1-remove-entry.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 2 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/catalogue.rs, first changed line 14
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 2 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

src/catalogue.rs restored
src/catalogue.rs: SURVIVED — no test distinguished the mutation
```

## out-A2-duplicate-id.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 2 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/catalogue.rs, first changed line 14
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 2 tests
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test catalogue::tests::ids_are_unique ... FAILED

failures:

---- catalogue::tests::ids_are_unique stdout ----

thread 'catalogue::tests::ids_are_unique' (1284087) panicked at src/catalogue.rs:28:13:
fl-1 repeats
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    catalogue::tests::ids_are_unique

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
src/catalogue.rs restored
src/catalogue.rs: caught
```

## out-A3-list-drops-last.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 2 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/report.rs, first changed line 7
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 2 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

src/report.rs restored
src/report.rs: SURVIVED — no test distinguished the mutation
```

## out-A4-pin-remove-entry.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test catalogue::tests::mark_two_is_declared ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/catalogue.rs, first changed line 14
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test catalogue::tests::mark_two_is_declared ... FAILED

failures:

---- catalogue::tests::mark_two_is_declared stdout ----

thread 'catalogue::tests::mark_two_is_declared' (1284883) panicked at src/catalogue.rs:33:30:
called `Option::unwrap()` on a `None` value
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    catalogue::tests::mark_two_is_declared

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
src/catalogue.rs restored
src/catalogue.rs: caught
```

## out-A5-pin-harmless-relabel.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test catalogue::tests::mark_two_is_declared ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/catalogue.rs, first changed line 14
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test catalogue::tests::mark_two_is_declared ... FAILED
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok

failures:

---- catalogue::tests::mark_two_is_declared stdout ----

thread 'catalogue::tests::mark_two_is_declared' (1285276) panicked at src/catalogue.rs:34:9:
assertion `left == right` failed
  left: "River flow (mark 2)"
 right: "River flow, mark 2"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    catalogue::tests::mark_two_is_declared

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
src/catalogue.rs restored
src/catalogue.rs: caught
```

## out-A6-pin-list-drops-last.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::mark_two_is_declared ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test catalogue::tests::ids_are_unique ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/report.rs, first changed line 7
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::mark_two_is_declared ... ok
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

src/report.rs restored
src/report.rs: SURVIVED — no test distinguished the mutation
```

## out-A7-assembler-list-drops-last.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/report.rs, first changed line 7
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... FAILED

failures:

---- report::tests::the_page_lists_every_sensor_it_is_given stdout ----

thread 'report::tests::the_page_lists_every_sensor_it_is_given' (1286092) panicked at src/report.rs:38:13:
zz-3 is missing from the page
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    report::tests::the_page_lists_every_sensor_it_is_given

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
src/report.rs restored
src/report.rs: caught
```

## out-A8-entry-wrong-limit.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/catalogue.rs, first changed line 14
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

src/catalogue.rs restored
src/catalogue.rs: SURVIVED — no test distinguished the mutation
```

## out-B1-old-value.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/catalogue.rs, first changed line 13
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

src/catalogue.rs restored
src/catalogue.rs: SURVIVED — no test distinguished the mutation
```

## out-B2-le.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/report.rs, first changed line 13
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

src/report.rs restored
src/report.rs: SURVIVED — no test distinguished the mutation
```

## out-B3-hardcoded.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/report.rs, first changed line 13
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 3 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

src/report.rs restored
src/report.rs: SURVIVED — no test distinguished the mutation
```

## out-B4-old-value.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok
test report::tests::mark_one_detects_from_the_data_sheet_limit ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/catalogue.rs, first changed line 13
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok
test report::tests::mark_one_detects_from_the_data_sheet_limit ... FAILED

failures:

---- report::tests::mark_one_detects_from_the_data_sheet_limit stdout ----

thread 'report::tests::mark_one_detects_from_the_data_sheet_limit' (1288208) panicked at src/report.rs:46:9:
assertion `left == right` failed
  left: "fl-1: below detection (<0.1 m3/s)"
 right: "fl-1: 0.05 m3/s"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    report::tests::mark_one_detects_from_the_data_sheet_limit

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
src/catalogue.rs restored
src/catalogue.rs: caught
```

## out-B5-le.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::mark_one_detects_from_the_data_sheet_limit ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/report.rs, first changed line 13
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok
test report::tests::mark_one_detects_from_the_data_sheet_limit ... FAILED

failures:

---- report::tests::mark_one_detects_from_the_data_sheet_limit stdout ----

thread 'report::tests::mark_one_detects_from_the_data_sheet_limit' (1288629) panicked at src/report.rs:46:9:
assertion `left == right` failed
  left: "fl-1: below detection (<0.05 m3/s)"
 right: "fl-1: 0.05 m3/s"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    report::tests::mark_one_detects_from_the_data_sheet_limit

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
src/report.rs restored
src/report.rs: caught
```

## out-B6-hardcoded.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::mark_one_detects_from_the_data_sheet_limit ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/report.rs, first changed line 13
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::mark_one_detects_from_the_data_sheet_limit ... FAILED

failures:

---- report::tests::mark_one_detects_from_the_data_sheet_limit stdout ----

thread 'report::tests::mark_one_detects_from_the_data_sheet_limit' (1289040) panicked at src/report.rs:46:9:
assertion `left == right` failed
  left: "fl-1: below detection (<0.05 m3/s)"
 right: "fl-1: 0.05 m3/s"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    report::tests::mark_one_detects_from_the_data_sheet_limit

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
src/report.rs restored
src/report.rs: caught
```

## out-B7-relabel.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::mark_one_detects_from_the_data_sheet_limit ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/catalogue.rs, first changed line 13
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test catalogue::tests::ids_are_unique ... ok
test report::tests::mark_one_detects_from_the_data_sheet_limit ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

src/catalogue.rs restored
src/catalogue.rs: SURVIVED — no test distinguished the mutation
```

## out-R1-old-value.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_at_the_limit_is_a_detection ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/catalogue.rs, first changed line 13
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_at_the_limit_is_a_detection ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

src/catalogue.rs restored
src/catalogue.rs: SURVIVED — no test distinguished the mutation
```

## out-R2-le.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_at_the_limit_is_a_detection ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/report.rs, first changed line 13
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::a_reading_at_the_limit_is_a_detection ... FAILED

failures:

---- report::tests::a_reading_at_the_limit_is_a_detection stdout ----

thread 'report::tests::a_reading_at_the_limit_is_a_detection' (1291310) panicked at src/report.rs:46:9:
assertion `left == right` failed
  left: "zz-1: below detection (<1 u)"
 right: "zz-1: 1 u"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    report::tests::a_reading_at_the_limit_is_a_detection

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
src/report.rs restored
src/report.rs: caught
```

## out-R3-hardcoded.txt

```
baseline: build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
baseline: running the command over the unmutated tree
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_at_the_limit_is_a_detection ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fieldkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

mutation applied to src/report.rs, first changed line 13
build probe: cargo test --no-run
   Compiling fieldkit v0.1.0 (<fixture>)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
  Executable unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)
  Executable unittests src/main.rs (target/debug/deps/fieldkit-9748aa4a070de0bb)
running: cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/fieldkit-5972c27145e09b28)

running 4 tests
test catalogue::tests::ids_are_unique ... ok
test report::tests::a_reading_under_the_limit_is_not_a_measurement ... ok
test report::tests::the_page_lists_every_sensor_it_is_given ... ok
test report::tests::a_reading_at_the_limit_is_a_detection ... FAILED

failures:

---- report::tests::a_reading_at_the_limit_is_a_detection stdout ----

thread 'report::tests::a_reading_at_the_limit_is_a_detection' (1291721) panicked at src/report.rs:45:9:
assertion failed: line(&s, 0.99).contains("below detection")
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    report::tests::a_reading_at_the_limit_is_a_detection

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
src/report.rs restored
src/report.rs: caught
```

## run.sh

```
#!/bin/bash
# usage: run.sh label file old new [test command args]
K=<klarch>
export CARGO_TARGET_DIR=$PWD/target
l=$1 f=$2 o=$3 n=$4; shift 4
echo "### $l"
$K mutate run --file "$f" --replace "$o" --with "$n" --build 'cargo test --no-run' -- cargo test "$@" > ../out-$l.txt 2>&1; echo "tool exit $?"
grep -E "^test .*(FAILED|ok)$|panicked|caught|survived|verdict|surviv|SURVIV|refus|error" ../out-$l.txt | sort | uniq -c
```
