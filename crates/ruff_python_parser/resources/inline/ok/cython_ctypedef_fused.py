# parse_options: {"mode": "cython"}
ctypedef fused number:
    int
    double
    float complex
ctypedef fused pointer_or_value:
    int*
    int
cdef fused empty:
    pass
