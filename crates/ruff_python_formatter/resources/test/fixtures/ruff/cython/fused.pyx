ctypedef fused numeric:  # the specialisations Cython will generate
    int
    double


cdef fused string_t:
    char *

    bytes
    unicode


ctypedef fused nothing:
    pass

ctypedef fused commented_nothing:  # Header comment for an empty fused type.
    # The formatter synthesizes the required pass.
    pass  # Trailing comment for the synthesized pass.

# The blank lines after a synthesized pass's trailing comment are counted once.
cdef int after_commented_nothing = 1
