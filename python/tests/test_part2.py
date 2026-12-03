"""Part 2: return values and error details through the C binding."""

import pytest
import ricemath_extreme as rx


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_sample_l_moments(suffix: str) -> None:
    """Given sorted data, when bound, then sample L-moments are returned."""
    result = getattr(rx, "sample_l_moments" + suffix)([1.0, 2.0, 3.0, 4.0])
    assert result.l1 == 2.5
