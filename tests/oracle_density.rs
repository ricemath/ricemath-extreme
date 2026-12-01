//! Fast, standard-library checks of oracle density grids and output protection.

use std::process::Command;

#[test]
fn density_preserves_base_points_and_protects_fixtures() -> Result<(), Box<dyn core::error::Error>>
{
    // Given the generator, when density grows, then grids retain every original point.
    // Extract only the grid and CLI helpers so the gate needs no oracle packages.
    let script = r#"
import argparse
import ast
from pathlib import Path
import tempfile

path = Path('tools/oracle/gen_fixtures.py')
tree = ast.parse(path.read_text())
names = {'grid', 'parse_args'}
nodes = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in names]
assert len(nodes) == len(names), 'density helpers missing'
namespace = dict(argparse=argparse, Path=Path, FIX=Path('tests/fixtures').resolve())
exec(compile(ast.Module(body=nodes, type_ignores=[]), str(path), 'exec'), namespace)
grid, parse_args = namespace['grid'], namespace['parse_args']
for points in ([0., 1e-300, .5, 1.], [-2., 0., 3.], [(0., 1.), (10., 2.5), (1e6, 1.)]):
    assert grid(points, 0, 1) == points
    for density in (2, 10):
        dense = [p for phase in range(density) for p in grid(points, phase, density)]
        assert len(set(dense)) == density * len(points)
        assert set(points) <= set(dense)
        assert all(min(points) <= p <= max(points) for p in dense)
for args in (['--density', '0'], ['--density', '-1'], ['--density', '1.5'],
             ['--density', '2'], ['--density', '2', '--out', 'tests/fixtures'],
             ['--density', '2', '--out', 'tests/fixtures/nested']):
    try:
        parse_args(['--date', '2026-12-01', *args])
    except SystemExit as error:
        assert error.code == 2
    else:
        raise AssertionError(args)
assert parse_args(['--date', '2026-12-01']).density == 1
with tempfile.TemporaryDirectory() as folder:
    args = parse_args(['--date', '2026-12-01', '--density', '10', '--out', folder])
    assert args.density == 10
    assert args.out == Path(folder).resolve()
text = Path('tools/oracle/README.md').read_text()
assert '--density' in text and '--out' in text
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}
