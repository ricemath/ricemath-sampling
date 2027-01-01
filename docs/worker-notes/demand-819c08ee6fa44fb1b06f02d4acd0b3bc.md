Continue the retained implementation and resolve the reported generated-form documentation lint findings.
Read the repository rules and inspect the affected checker before changing it.
Keep generated output intact and run focused documentation and lint checks; the factory runs the full gate.
Reproduced all three FURB124 findings; changed the adjacent self-test comparisons into one equality chain while retaining all checked paths and names. Running focused documentation, generation and lint checks next.
