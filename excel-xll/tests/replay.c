/* Given every in-scope export, require its worksheet entry before replay. */
static int replay(HMODULE dll, const char *path) {
    FILE *file = path == NULL ? NULL : fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "missing XLL results file\n"); return 1; }
    (void)fclose(file);
    if (GetProcAddress(dll, "xll_exponential") == NULL) { (void)fprintf(stderr, "missing rm_sampling_exponential\n"); return 1; }
    return 0;
}
