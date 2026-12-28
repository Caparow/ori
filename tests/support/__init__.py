"""Checks depend on Python assertions, including in the individual suites."""
if not __debug__:
    raise RuntimeError("Ori checks require assertions. Disable -O and PYTHONOPTIMIZE.")
