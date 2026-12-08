# Releasing pyrmathextreme to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them when a tag `py-v*` is pushed.
Nothing is uploaded by a merge or by a plain push. The upload uses PyPI trusted publishing: no token and no secret.

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI before the first tag. The fields:

- PyPI project: `pyrmathextreme`
- Owner: `ricemath`
- Repository: `ricemath-extreme`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Version

The Python version follows the crate version: `version` in `python/pyproject.toml` equals `version` in the root
`Cargo.toml`, and `tools/gate.sh` fails when they differ. The first PyPI release is 0.1.1 and its tag is
`py-v0.1.1`.

## Release steps

1. Bump `version` in `python/pyproject.toml` together with the crate version (for example `0.1.1`).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch (for example `py-v0.1.1`).
4. The workflow builds the wheels, checks that the version equals the tag, checks the file names in `dist`,
   and publishes with `pypa/gh-action-pypi-publish`.

The tag `v*` (the Rust crate tag) does not start this workflow.
