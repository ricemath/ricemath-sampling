/* Given the guide, when exported UDFs run, then its names and example agree. */
static void docs_value(char *line, size_t capacity, const char *formula, const XLOPER12 *value) {
    if (value != NULL && value->xltype == xltypeNum) {
        (void)snprintf(line, capacity, "%s | %.12g", formula, value->val.num);
    } else if (value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum) {
        (void)snprintf(line, capacity, "%s | #NUM!", formula);
    } else { (void)snprintf(line, capacity, "%s | unexpected XLL result", formula); }
}
static void docs_example(HMODULE dll, char lines[4][160]) {
    scalar open; bound exponential; bound bernoulli; uint64_t word = UINT64_C(1) << 52;
    load((void *)&open, sizeof open, dll, "xll_uniform_open");
    load((void *)&exponential, sizeof exponential, dll, "xll_exponential");
    load((void *)&bernoulli, sizeof bernoulli, dll, "xll_bernoulli");
    XLOPER12 cells[4] = {{.xltype = xltypeNum}, {.xltype = xltypeNum}, {.xltype = xltypeNum}, {.xltype = xltypeNum}};
    for (size_t i = 0; i < 4; ++i) { memcpy(&cells[i].val.num, &word, sizeof word); }
    XLOPER12 rng = {.val.array = {cells, 1, 4}, .xltype = xltypeMulti};
    docs_value(lines[0], 160, "=SAMPLING.UNIFORM_OPEN(2^52)", open(0x1p52));
    docs_value(lines[1], 160, "=SAMPLING.EXPONENTIAL(2,A1:D1)", exponential(2, &rng));
    docs_value(lines[2], 160, "=SAMPLING.BERNOULLI(0.75,A1:D1)", bernoulli(0.75, &rng));
    docs_value(lines[3], 160, "=SAMPLING.EXPONENTIAL(-1,A1:D1)", exponential(-1, &rng));
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
}
static int docs_line(FILE *file, char *line, size_t capacity) {
    line[0] = '\0'; if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    size_t end = strcspn(line, "\r\n"); if (end >= capacity) { return 0; }
    line[end] = '\0'; return 1; }
static int docs_output(FILE *file, const char *const lines[4]) {
    char line[2048] = {0};
    if (docs_line(file, line, sizeof line) == 0 || strcmp(line, "```text") != 0) {
        (void)fprintf(stderr, "XLL docs: expected text fence, found: %s\n", line); return 1;
    }
    for (size_t i = 0; i < 4; ++i) {
        if (docs_line(file, line, sizeof line) == 0 || strcmp(line, lines[i]) != 0) {
            (void)fprintf(stderr, "XLL docs example line %llu: expected [%s], found [%s]\n", (unsigned long long)(i + 1), lines[i], line); return 1;
        }
    }
    if (docs_line(file, line, sizeof line) == 0 || strcmp(line, "```") != 0) {
        (void)fprintf(stderr, "XLL docs: expected closing fence, found: %s\n", line); return 1;
    } return 0;
}
/* Given the legacy guide entry, require the deprecation marker and canonical replacement. */
static int docs_deprecated_alias(const char *name, const char *line) {
    return strcmp(name, "SAMPLING.LATIN_HYPERCUBE_CENTRED") == 0 && strstr(line, "Deprecated forwarding alias of `SAMPLING.LATIN_HYPERCUBE_CENTERED`") == NULL;
}
static int test_docs(HMODULE dll) {
    char lines[4][160]; docs_example(dll, lines);
    const char *const expected[] = {lines[0], lines[1], lines[2], lines[3]};
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)fputs("XLL docs: cannot open docs/excel-xll.md\n", stderr); return 1; }
    unsigned found[sizeof names / sizeof names[0]] = {0};
    char line[2048]; int checked = 0; int errors = 0;
    while (docs_line(file, line, sizeof line) != 0) {
        for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
            char entry[128]; (void)snprintf(entry, sizeof entry, "| `%s` |", names[i]);
            if (strstr(line, entry) != NULL && registered[i] == 1) {
                found[i] = 1;
                errors += docs_deprecated_alias(names[i], line);
            }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++checked; errors += docs_output(file, expected);
        }
    }
    if (checked != 1) { (void)fputs("XLL docs: expected one example marker\n", stderr); ++errors; }
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (found[i] == 0) { (void)fprintf(stderr, "XLL docs: missing registered function %s\n", names[i]); ++errors; }
    }
    if (ferror(file) != 0) { ++errors; } if (fclose(file) != 0) { ++errors; }
    return errors; }
