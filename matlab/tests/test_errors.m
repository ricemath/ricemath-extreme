function test_errors()
    % TEST_ERRORS Public error forms preserve the C detail and Rust Display text.
    %   Copyright (c) 2026 Kevin J. Rice
    printf('The tests of this file are the %%!test blocks below.\n');
end

%!test
%! % Given invalid scale, two outputs return the C status and detail without throwing.
%! [r, err] = ricemath.extreme.gev_cdf(0, 0, -1, 0);
%! assert(isempty(r));
%! assert(err.status, 769);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'scale');
%! assert(err.reason, 'must be finite and greater than 0');
%! assert(err.message, 'invalid input scale: must be finite and greater than 0');

%!test
%! % Given invalid scale, one output throws with the Rust Display text.
%! caught = false;
%! try
%!   r = ricemath.extreme.gev_cdf(0, 0, -1, 0);
%! catch err
%!   caught = true;
%!   assert(err.identifier, 'ricemath:extreme:invalid_input');
%!   assert(err.message, 'invalid input scale: must be finite and greater than 0');
%! end
%! assert(caught);

%!test
%! % Given a finite result, two outputs return an empty error.
%! [r, err] = ricemath.extreme.gev_cdf(0, 0, 1, 0);
%! assert(isfinite(r));
%! assert(isempty(err));
