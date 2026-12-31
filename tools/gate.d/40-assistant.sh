step "assistant: descriptions of the functions, true examples, word search"
export RICEMATH_COSMO_LIB="$PWD/target/release/libricemath_cosmo_capi.so" PYTHONPATH=python
python3 tools/check_assistant.py pyrmathcosmo --self-test
python3 tools/check_assistant.py pyrmathcosmo
