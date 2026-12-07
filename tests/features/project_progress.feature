Feature: Factory progress block in README
  Scenario: README refresh uses ordinary project tasks
    Given README.md, when the task is authored, then it contains exactly the supplied factory-progress block between one pair of markers, after the first heading if absent.
    Given the reviewed diff, when it enters the ordinary project lane, then only the progress block in README.md changes; no direct development-branch push occurs.
    Given this README-only task, when it is implemented and validated, then tests run under one minute, no whole-board or logfile reads occur, and the Petri net is unchanged.
