Implement the assigned MATLAB error forms and fixture replay within the three named MATLAB files.
Read the plan and existing binding contracts, then write error tests before changing the helper.
Validate all fixture results through public wrappers and run the declared repository gate.
Record replay counts, runtime, failures and any environment limits here for review.
Inspection found a scope blocker: generated public wrappers declare only one output, and mex_core.c throws without exposing status or detail. Both files are explicitly forbidden by this packet. The existing test_errors.m already tests the requested public forms; run it to establish the failure before asking for the minimal scope extension.
Focused Octave test_errors.m fails before entering the helper: gev_cdf: function called with too many outputs. No MEX build is needed to reproduce this wrapper signature failure. Recorded NEEDS_OWNER.json with two scope options and recommended extending the generator/generated-wrapper/gateway scope. Stopping without source changes; the full gate and replay remain pending the owner decision.
