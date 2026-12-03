import new_tests

open new_tests.legacy__lean_native__lib

/-- Runs the snapshot natively: an operand evaluated eagerly would spin -/
def main : IO UInt32 := do
  if closed_or true == .ok true && closed_and false == .ok false then
    return 0
  IO.eprintln "lazy `&&`/`||` returned a wrong result"
  return 1
