I will inspect the current Python number forms and the post-check refurb failure.
I will keep the existing task scope and use focused checks only, as required by this run.
I will correct any reproducible lint findings and record the checks and remaining limits here.
The base already contains the number-form implementation; focused refurb on the dispatcher, generator and form tests passed with no output. I am checking the broader Python scope and replay tests before making any code change.
Broader refurb found FURB173 and FURB115 in two existing Python tests; I applied their equivalent expressions. Number-form tests passed; replay needs the gate's RICEMATH_EXTREME_RESULTS variable, and the assistant checker needs its package argument. I will rerun both with the declared gate arguments.
The broad replay invocation incorrectly exposed the replay stream to legacy test_part1 tests, which the gate runs without that variable. I am now running the exact separate gate invocations. Workspace clippy passed with warnings denied; assistant catalogue and self-test passed. Refurb and Python lint are being rechecked after the two expression fixes.
