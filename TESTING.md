Run from an x64 MSVC developer terminal:

rustc --test src/roadfeel.rs -o roadfeel-tests.exe
.\roadfeel-tests.exe
rustc --test src/manualfeel.rs -o manualfeel-tests.exe
.\manualfeel-tests.exe
rustc --test src/vehicle_route.rs -o vehicle-route-tests.exe
.\vehicle-route-tests.exe
rustc --test src/pad_priority.rs -o pad-priority-tests.exe
.\pad-priority-tests.exe
cargo build --release --locked

Expected: 7 + 17 + 4 + 3 = 31 tests.