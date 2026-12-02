Review the existing profile interval implementation and the reported line-budget failure.
Reuse the existing oracle row reader and reduce the authorized change to fit the budget.
Run the focused Rust tests and the project gate before handing back the result.
Confirmed the generator already reuses read_rows; replaced duplicate MLE validation with profile_data, preserving the exact checks and their order.
Finished: removed seven net source lines through shared validation; focused f32/f64 tests passed and the full gate ended GATE GREEN.
