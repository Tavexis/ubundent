# Pull Request Template

## Description

<!-- Provide a clear and concise description of the changes in this PR. -->

## Related Issue

<!-- Link to the issue this PR addresses (e.g., "Fixes #123", "Closes #456"). -->

## Type of Change

<!-- Mark the relevant option with an 'x' -->

- [ ] Bug fix (non-breaking change that fixes an issue)
- [ ] New feature (non-breaking change that adds functionality)
- [ ] Breaking change (fix or feature that would cause existing functionality to not work as expected)
- [ ] Documentation update
- [ ] Performance improvement
- [ ] Refactoring (no functional changes)
- [ ] Test improvements
- [ ] CI/CD changes
- [ ] Dependency updates

## Component(s) Affected

<!-- Mark all that apply -->

- [ ] ubundent-core
- [ ] ubundent-collector
- [ ] ubundent-storage
- [ ] ubundent-graph
- [ ] ubundent-analysis
- [ ] ubundent-cli
- [ ] ubundent-tui
- [ ] Migrations
- [ ] Tests
- [ ] Documentation
- [ ] CI/CD
- [ ] Configuration

## Changes Made

<!-- List the specific changes made in this PR. Be thorough. -->

## Testing

<!-- Describe how you tested these changes. -->

### Unit Tests
- [ ] All existing tests pass
- [ ] New unit tests added for new functionality

### Integration Tests
- [ ] Integration tests pass
- [ ] New integration tests added

### Manual Testing
- [ ] Tested locally with `cargo run -- <command>`
- [ ] Tested with release build (`cargo build --release`)
- [ ] Tested edge cases (describe):

## Checklist

<!-- Mark all that apply -->

- [ ] Code follows the project's style guidelines (`cargo fmt --check`)
- [ ] Code passes all clippy lints (`cargo clippy --workspace --all-targets`)
- [ ] All tests pass (`cargo test --workspace`)
- [ ] Documentation updated for any user-facing changes
- [ ] CHANGELOG.md updated (for user-facing changes)
- [ ] No new compiler warnings
- [ ] No `unwrap()`/`expect()` in production paths without justification
- [ ] No unsafe code without safety documentation
- [ ] Database migrations are backward compatible (if applicable)
- [ ] Configuration changes are backward compatible (if applicable)
- [ ] Commits follow Conventional Commits format

## Screenshots / Recordings

<!-- If this PR affects the TUI or CLI output, include screenshots or recordings. -->

## Performance Impact

<!-- If this PR affects performance, describe the impact and include benchmarks if available. -->

## Breaking Changes

<!-- If this PR introduces breaking changes, describe them and the migration path. -->

## Additional Notes

<!-- Any additional information, context, or concerns. -->