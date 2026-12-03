"""Part 2: exact Rust core results and per-call C error details."""

import struct

import pytest
import ricemath_extreme as rx

DATA = ([float(i) for i in range(1, 11)], [float(i * i) for i in range(1, 11)])
COV = [[0.1, 0.0, 0.0], [0.0, 0.2, 0.0], [0.0, 0.0, 0.01]]
# Hex bit patterns recorded from one direct Rust core run, separately at f64 and f32.
# These binding checks compare f32 with struct.pack("<f", v), without widening its bits.
ROWS = [
    (
        "gev_l_moments",
        (
            0.0,
            1.0,
            0.0,
        ),
        "3fe2788cfc6fb619,3fe62e42fefa39ef,3fbe27076e2af2db,3fc5c01a39fbd680",
        "3f13c468,3f317218,3df13839,3e2e00d0",
    ),
    (
        "gev_l_moments",
        (
            1.0,
            2.0,
            0.2,
        ),
        "4005236cae768796,3ffbb2f4bd3940de,3fe0e6cd0453aca2,3fd386a46c92c488",
        "40291b66,3fdd97a7,3f073666,3e9c3520",
    ),
    ("gev_l_kurtosis", (0.0,), "3fc33f7cde14cf2f", "3e19fbe7"),
    ("gev_l_kurtosis", (0.2,), "3fcbe850cf78555e", "3e5f424b"),
    (
        "gev_return_level",
        (
            10.0,
            0.0,
            1.0,
            0.0,
        ),
        "400200c095d659de",
        "40100605",
    ),
    (
        "gev_return_level",
        (
            20.0,
            1.0,
            2.0,
            0.2,
        ),
        "402239cd70298a84",
        "4111ce6c",
    ),
    (
        "gev_return_level_gradient",
        (
            10.0,
            0.0,
            1.0,
            0.0,
        ),
        "3ff0000000000000,400200c095d659de,400441b15a305bc7",
        "3f800000,40100605,40220d8c",
    ),
    (
        "gev_return_level_gradient",
        (
            20.0,
            1.0,
            2.0,
            0.2,
        ),
        "3ff0000000000000,401039cd70298a84,402a77fddc2cc3cb",
        "3f800000,4081ce6c,4153bfea",
    ),
    (
        "gev_return_level_variance",
        (
            10.0,
            0.0,
            1.0,
            0.0,
            COV,
        ),
        "3ff2d4c4018444c6",
        "3f96a621",
    ),
    (
        "gev_return_level_variance",
        (
            20.0,
            1.0,
            2.0,
            0.2,
            COV,
        ),
        "401491dac8daf9a5",
        "40a48ed4",
    ),
    (
        "gev_return_level_interval",
        (
            10.0,
            0.0,
            1.0,
            0.0,
            COV,
            1.96,
        ),
        "3fbfbfce6a13f140,401181c15c2e0a19",
        "3dfdfe60,408c0e0c",
    ),
    (
        "gev_return_level_interval",
        (
            20.0,
            1.0,
            2.0,
            0.2,
            COV,
            1.96,
        ),
        "4012ac409c338375,402b1d7a9239534e",
        "40956207,4158ebd4",
    ),
    (
        "gev_return_period",
        (
            3.0,
            0.0,
            1.0,
            0.0,
        ),
        "403496f5a3ed6f0a",
        "41a4b7ad",
    ),
    (
        "gev_return_period",
        (
            4.0,
            1.0,
            2.0,
            0.2,
        ),
        "4010f0fecdf4d638",
        "408787f7",
    ),
    (
        "gpd_l_moments",
        (
            0.0,
            1.0,
            0.0,
        ),
        "3ff0000000000000,3fe0000000000000,3fc5555555555555,3fd5555555555555",
        "3f800000,3f000000,3e2aaaab,3eaaaaab",
    ),
    (
        "gpd_l_moments",
        (
            1.0,
            2.0,
            0.2,
        ),
        "400c000000000000,3ff638e38e38e38d,3fe30c30c30c30c2,3fdb6db6db6db6dc",
        "40600000,3fb1c71d,3f186187,3edb6db8",
    ),
    ("gpd_l_kurtosis", (0.0,), "3fc5555555555555", "3e2aaaab"),
    ("gpd_l_kurtosis", (0.2,), "3fcfc267f099fc28", "3e7e1341"),
    (
        "gpd_return_level",
        (
            10.0,
            0.5,
            0.0,
            1.0,
            0.0,
        ),
        "3ff9c041f7ed8d33",
        "3fce0210",
    ),
    (
        "gpd_return_level",
        (
            20.0,
            0.5,
            0.0,
            2.0,
            0.2,
        ),
        "4017654e6912f0cf",
        "40bb2a74",
    ),
    (
        "gpd_return_level_gradient",
        (
            10.0,
            0.5,
            0.0,
            1.0,
            0.0,
        ),
        "4000000000000000,3ff9c041f7ed8d33,3ff4b8ea2b8a4df4",
        "40000000,3fce0210,3fa5c752",
    ),
    (
        "gpd_return_level_gradient",
        (
            20.0,
            0.5,
            0.0,
            2.0,
            0.2,
        ),
        "40195bb8f6d46053,4007654e6912f0cf,401cfed3c8ad1b08",
        "40caddc8,403b2a74,40e7f6a0",
    ),
    (
        "gpd_return_level_variance",
        (
            10.0,
            0.5,
            0.0,
            1.0,
            0.0,
            COV,
        ),
        "3fedea24fc83e452",
        "3f6f5127",
    ),
    (
        "gpd_return_level_variance",
        (
            20.0,
            0.5,
            0.0,
            2.0,
            0.2,
            COV,
        ),
        "40190518d0de09d7",
        "40c828c8",
    ),
    (
        "gpd_return_level_interval",
        (
            10.0,
            0.5,
            0.0,
            1.0,
            0.0,
            COV,
            1.96,
        ),
        "bfd247a0430399b4,400c0936004e006a",
        "be923d04,406049b0",
    ),
    (
        "gpd_return_level_interval",
        (
            20.0,
            0.5,
            0.0,
            2.0,
            0.2,
            COV,
            1.96,
        ),
        "3fee4dab6532d8a8,40258073b2bfc344",
        "3f726d58,412c039e",
    ),
    (
        "gpd_return_period",
        (
            3.0,
            0.5,
            0.0,
            1.0,
            0.0,
        ),
        "404415e5bf6fb106",
        "4220af2e",
    ),
    (
        "gpd_return_period",
        (
            4.0,
            0.5,
            0.0,
            2.0,
            0.2,
        ),
        "4025835158b827fb",
        "412c1a8c",
    ),
    (
        "sample_l_moments",
        (DATA[0],),
        "4016000000000001,3ffd555555555555,0,0",
        "40b00000,3feaaaab,0,0",
    ),
    (
        "sample_l_moments",
        (DATA[1],),
        "4043400000000000,40342aaaaaaaaaaa,4011999999999999,3fcbed61bed61bed",
        "421a0000,41a15556,408ccccc,3e5f6b0c",
    ),
    (
        "gev_fit_pwm",
        (DATA[0],),
        "401170c2e9fd1ec1,4009e5805958e9f1,bfd22960d3138872",
        "408b8618,404f2c05,be914b0c",
    ),
    (
        "gev_fit_pwm",
        (DATA[1],),
        "4034c4e154cde239,403b0ce64901823f,3fb2dee53f9983ea",
        "41a6270c,41d86735,3d96f710",
    ),
    (
        "gpd_fit_pwm",
        (
            DATA[0],
            0.0,
        ),
        "0,4026000000000002,bff0000000000002",
        "0,41300000,bf800000",
    ),
    (
        "gpd_fit_pwm",
        (
            DATA[1],
            0.0,
        ),
        "0,4041800000000002,3fb745d1745d1730",
        "0,420bfffe,3dba2ea0",
    ),
    (
        "gev_fit_mle",
        (DATA[0],),
        "4012fb0e41eccfbb,400875fb6f7e7348,bfddbe01b213f991",
        "4097d872,4043afde,beedf011",
    ),
    (
        "gev_fit_mle",
        (DATA[1],),
        "4032fe0a1bc4266a,40349e86ebae68e8,3fd6e85e85afd0e0",
        "4197f052,41a4f439,3eb742ee",
    ),
    (
        "runs_cluster_count",
        (
            DATA[0],
            0.0,
            1,
        ),
        "1",
        "1",
    ),
    (
        "runs_cluster_count",
        (
            DATA[1],
            0.0,
            2,
        ),
        "1",
        "1",
    ),
    (
        "runs_extremal_index",
        (
            DATA[0],
            0.0,
            1,
        ),
        "3fb999999999999a",
        "3dcccccd",
    ),
    (
        "runs_extremal_index",
        (
            DATA[1],
            0.0,
            2,
        ),
        "3fb999999999999a",
        "3dcccccd",
    ),
    (
        "intervals_extremal_index",
        (
            DATA[0],
            0.0,
        ),
        "3ff0000000000000",
        "3f800000",
    ),
    (
        "intervals_extremal_index",
        (
            DATA[1],
            0.0,
        ),
        "3ff0000000000000",
        "3f800000",
    ),
    (
        "mean_excess",
        (
            DATA[0],
            0.0,
        ),
        "4016000000000000",
        "40b00000",
    ),
    (
        "mean_excess",
        (
            DATA[1],
            0.0,
        ),
        "4043400000000000",
        "421a0000",
    ),
    (
        "gpd_mean_excess",
        (
            3.0,
            0.0,
            1.0,
            0.0,
        ),
        "3ff0000000000000",
        "3f800000",
    ),
    (
        "gpd_mean_excess",
        (
            4.0,
            0.0,
            2.0,
            0.2,
        ),
        "400bffffffffffff",
        "40600000",
    ),
    (
        "hill_estimator",
        (
            DATA[0],
            2,
        ),
        "3fc5d1bdbf5809ca",
        "3e2e8dee",
    ),
    (
        "hill_estimator",
        (
            DATA[1],
            2,
        ),
        "3fd5d1bdbf5809ca",
        "3eae8dee",
    ),
    (
        "moment_estimator",
        (
            DATA[0],
            2,
        ),
        "c0124252d98ee98b",
        "c092129e",
    ),
    (
        "moment_estimator",
        (
            DATA[1],
            2,
        ),
        "c01193c4eb94293c",
        "c08c9e26",
    ),
    (
        "pickands_estimator",
        (
            DATA[0],
            2,
        ),
        "bff0000000000000",
        "bf800000",
    ),
    (
        "pickands_estimator",
        (
            DATA[1],
            2,
        ),
        "bfd49a784bcd1b8a",
        "bea4d3c4",
    ),
]


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(("name", "args", "f64", "f32"), ROWS)
def test_core_bits(name: str, args: tuple, f64: str, f32: str, suffix: str) -> None:
    """Given valid inputs, when bound at either precision, then every core bit matches."""
    result = getattr(rx, name + suffix)(*args)
    if isinstance(result, rx.Params):
        result = (result.loc, result.scale, result.shape)
    elif isinstance(result, rx.LMoments):
        result = (result.l1, result.l2, result.l3, result.t3)
    elif not isinstance(result, tuple):
        result = (result,)
    expected = [int(v, 16) for v in (f32 if suffix else f64).split(",")]
    if name == "runs_cluster_count":
        assert result == tuple(expected)
        assert isinstance(result[0], int)
    else:
        actual = [
            int.from_bytes(struct.pack("<f" if suffix else "<d", v), "little") for v in result
        ]
        assert actual == expected


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args", "expected"),
    [
        ("gev_l_moments", (0.0, 0.0, 0.0), (513, "scale", "must be positive")),
        ("gev_return_level", (1.0, 0.0, 1.0, 0.0), (257, "period", "must be greater than one")),
        ("sample_l_moments", ([],), (513, "data", "too few values")),
        ("gev_fit_pwm", ([],), (513, "data", "too few values")),
        ("gev_fit_mle", ([],), (513, "data", "too few values")),
        ("hill_estimator", (DATA[0], 0), (769, "k", "requires 1 <= k < n")),
    ],
)
def test_error_detail(name: str, args: tuple, expected: tuple[int, str, str], suffix: str) -> None:
    """Given invalid input, when called, then the C status and detail survive the binding."""
    status, field, reason = expected
    with pytest.raises(rx.InvalidInputError) as caught:
        getattr(rx, name + suffix)(*args)
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        status,
        field,
        reason,
        (status >> 8) - 1,
    )


@pytest.mark.parametrize("cov", [[], [0.0] * 9, [[0.0] * 2] * 3])
def test_covariance_shape(cov: list) -> None:
    """Given a malformed covariance, when called, then no short C buffer is passed."""
    with pytest.raises((TypeError, ValueError)):
        rx.gev_return_level_variance(10.0, 0.0, 1.0, 0.0, cov)


@pytest.mark.parametrize("count", [-1, 1 << 128])
def test_count_range(count: int) -> None:
    """Given an out-of-range count, when called, then size_t cannot wrap it."""
    with pytest.raises(ValueError, match="count must fit size_t"):
        rx.hill_estimator(DATA[0], count)
