I will inspect the subset mutation sites and repository validation rules.
I will add a public API boundary test and document killed or equivalent mutants.
I will verify the regression against the mutation, then run the project gate.
Production code, fixtures, and dependencies will remain unchanged.
The merged regression tests already cover both sites; the reservoir comparison is equivalent because get_mut rejects index len. Started the 49-mutant run and added the missing report.
