# Changelog

## Unreleased

### Added

- Loading, finding and calling script functions: `Program::load`, `Program::function` and `Session::call`. Scripts can contain classes with `static` functions that take and give `int`, add, subtract and call each other.
- Errors with file and line for mistakes in scripts, and for everything not supported yet.
- `Limits` for each call: instructions, nested calls and memory.
