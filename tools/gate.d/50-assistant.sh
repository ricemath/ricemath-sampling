# Assistant descriptions: the check tool tests itself, then checks docs/assistant/ against the Python package.
step "assistant descriptions and search words"
PYTHONPATH=python RICEMATH_SAMPLING_LIB="$PWD/target/release/libricemath_sampling_capi.so" python3 -W ignore -I tools/check_assistant.py pyrmathsampling --self-test
PYTHONPATH=python RICEMATH_SAMPLING_LIB="$PWD/target/release/libricemath_sampling_capi.so" python3 -W ignore tools/check_assistant.py pyrmathsampling
