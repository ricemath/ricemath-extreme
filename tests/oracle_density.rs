//! Fast, standard-library checks of oracle density grids and output protection.

use std::process::Command;

#[test]
fn density_preserves_base_points_and_protects_fixtures() -> Result<(), Box<dyn core::error::Error>>
{
    // Given the generator, when density grows, then grids retain every original point.
    // Extract only the grid and CLI helpers so the gate needs no oracle packages.
    let script = SCRIPT;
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

const SCRIPT: &str = r"
import argparse
import ast
from pathlib import Path
import tempfile

path = Path('tools/oracle/gen_fixtures.py')
tree = ast.parse(path.read_text())
names = {'grid', 'parse_args', 'Row', 'scalar_rows', '_dist_rows', '_moment_rows',
         '_return_rows', '_mean_excess_rows', '_z_points', 'sample_specs', 'sample_rows'}
nodes = [n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))
         and n.name in names]
assert len(nodes) == len(names), 'density helpers missing'
constants = {'SHAPES', 'LOCSCALE', 'Z_GEV', 'Z_GPD', 'P_GRID', 'M_SHAPES',
             'M_LOCSCALE', 'PERIODS', 'GPD_PERIODS', 'RATES', 'GPD_LOCSCALE', 'SAMPLES', 'GEV_MLE_SAMPLES', 'GPD_MLE_SAMPLES'}
nodes += [n for n in tree.body if isinstance(n, ast.Assign)
          and any(isinstance(t, ast.Name) and t.id in constants for t in n.targets)]
namespace = dict(argparse=argparse, Path=Path, FIX=Path('tests/fixtures').resolve(), f32=float)
exec(compile(ast.Module(body=nodes, type_ignores=[]), str(path), 'exec'), namespace)
grid, parse_args = namespace['grid'], namespace['parse_args']
for points in ([0., 1e-300, .5, 1.], [-2., 0., 3.], [(0., 1.), (10., 2.5), (1e6, 1.)]):
    assert grid(points, 0, 1) == points
    for density in (2, 10):
        dense = [p for phase in range(density) for p in grid(points, phase, density)]
        assert len(set(dense)) == density * len(points)
        assert set(points) <= set(dense)
        assert all(min(points) <= p <= max(points) for p in dense)
from collections import Counter
rows = namespace['scalar_rows']
base, dense = rows(), rows(10)
key = lambda r: (r.function, r.variant, tuple(r.args))
assert set(map(key, base)) <= set(map(key, dense))
original_specs = namespace['SAMPLES']
namespace['SAMPLE_DATA'] = {name: list(range(spec[1])) for name, spec in original_specs.items()}
base_samples = namespace['sample_rows']()
namespace['SAMPLES'] = namespace['sample_specs'](10)
assert len(namespace['SAMPLES']) == 10 * len(original_specs)
assert all(namespace['SAMPLES'][name] == spec for name, spec in original_specs.items())
namespace['SAMPLE_DATA'] = {name: list(range(spec[1])) for name, spec in namespace['SAMPLES'].items()}
dense_samples = namespace['sample_rows'](10)
assert set(map(key, base_samples)) <= set(map(key, dense_samples))
# Explicit regressions also occur in the dense sweep; only original samples multiply.
regular_base = [r for r in base_samples
                if r.variant.partition('/')[0] not in (namespace['GEV_MLE_SAMPLES'] | namespace['GPD_MLE_SAMPLES'])]
assert len(dense_samples) == 10 * len(regular_base)
assert all(('gev_fit_mle', f'{name}/{field}', ()) in set(map(key, base_samples))
           for name in namespace['GEV_MLE_SAMPLES'] for field in ('loc', 'scale', 'shape'))
assert all(('gpd_fit_mle', f'{name}/{field}', (spec[2],)) in set(map(key, base_samples))
           for name, spec in namespace['GPD_MLE_SAMPLES'].items() for field in ('loc', 'scale', 'shape'))
counts = Counter(r.function for r in base)
dense_counts = Counter(r.function for r in dense)
assert counts.keys() == dense_counts.keys()
assert all(dense_counts[fun] >= 9 * count for fun, count in counts.items())
# Given scalar inputs, when checked, then each belongs to its declared grid.
def check_scalar_inputs(text):
    density = 1
    for line in text.splitlines():
        if not line.startswith('#'):
            break
        if line.startswith('# density:'):
            density = int(line.partition(':')[2])
            assert density > 0, 'density must be positive'
    expected = base if density == 1 else dense if density == 10 else rows(density)
    expected_keys = set(map(key, expected))
    for line in text.splitlines():
        if line.startswith('#') or line.startswith('function'):
            continue
        fun, variant, *columns = line.split('\t')
        if columns[5] == '-' and (variant == '-' or '/' not in variant and fun.endswith('l_moments')):
            args = tuple(float(v) for v in columns[:5] if v != '-')
            assert (fun, variant, args) in expected_keys, (fun, variant, args)

check_scalar_inputs(Path('tests/fixtures/values.tsv').read_text())
# Given density-ten inputs between base points, when checked, then they are accepted.
# Only input columns are needed: no oracle values or fixture files are created.
dense_inputs = '# density: 10\n' + '\n'.join(
    '\t'.join([r.function, r.variant, *map(str, r.args), *(['-'] * (6 - len(r.args)))])
    for r in dense)
check_scalar_inputs(dense_inputs)
# Given missing or wrong density metadata, the added inputs must still be rejected.
for invalid in (dense_inputs.partition('\n')[2],
                dense_inputs.replace('# density: 10', '# density: 2', 1),
                dense_inputs.replace('# density: 10', '# density: 0', 1)):
    try:
        check_scalar_inputs(invalid)
    except AssertionError:
        pass
    else:
        raise AssertionError('inputs outside the declared grid accepted')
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
    link = Path(folder) / 'values.tsv'
    link.symlink_to(namespace['FIX'] / 'values.tsv')
    try:
        parse_args(['--date', '2026-12-01', '--density', '10', '--out', folder])
    except SystemExit as error:
        assert error.code == 2
    else:
        raise AssertionError('output file symlink accepted')
text = Path('tools/oracle/README.md').read_text()
assert '--density' in text and '--out' in text
";
