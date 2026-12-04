Implement the MATLAB slice and buffer wrappers within the named task paths.
Read the plan, C API contract, and existing generator before changing the bindings.
Write shape coverage first, then regenerate wrappers and verify focused checks and the gate.
Keep generated output reproducible and preserve the existing C boundary contract.
Read the C header and scalar gateway: all new output buffers have fixed sizes; preserve broadcasting for scalar exports and validate vectors for slice exports.
