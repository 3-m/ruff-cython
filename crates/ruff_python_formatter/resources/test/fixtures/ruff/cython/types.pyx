# Sign and width keywords print sign first.
cdef unsigned long a
cdef long unsigned b
cdef unsigned long long c
cdef long long unsigned d
cdef signed char e
cdef short int f
cdef long double g

# Preserve comments when primitive type keywords are normalized.
cdef (
    long  # Keep the comment between the written type keywords.
    unsigned
) commented_primitive

# Comments around parts of a primitive type stay attached to its original spelling.
cdef (
    # Leading comment for a primitive type.
    long
    # Comment between primitive type keywords.
    unsigned  # Trailing comment on the primitive type.
) mixed_comments

# Type comments are preserved at nested indentation too.
cdef class TypeCommentContainer:
    cdef (
        long  # Nested primitive type comment.
        unsigned
    ) nested_member

# Qualifiers likewise keep their written order.
cdef const char *p
cdef volatile int q
cdef const volatile char *r
cdef volatile const char *s

# Dotted and templated names.
cdef np.ndarray array
cdef vector[int] numbers
cdef map[string, vector[int]] index

# C tuples, including the one-element form that needs a trailing comma.
cdef (int, double) point
cdef (int,) single

# Typed memoryviews.
cdef int[:] view
cdef double[:, :] matrix
cdef double[:, ::1] c_contiguous
cdef double[::1, :] f_contiguous
cdef int[::view.indirect_contiguous, ::view.contiguous] indirect

# Uncommented axes stay on one line, even in a long declaration.
cdef double[:, :, ::1] a_really_long_variable_name_for_testing_purposes_here = some_function_call(x)
cdef double[:, :, :, :, :, :, :, :] something_quite_long_name_really_long_x_yyyyyyyyyyyyyyyyyyyyyyyy

# Comments around memoryview axes.
cdef int[
    # first axis
    :,
    # second axis
    :
] own_line_comments
cdef int[
    :, # first
    : # second
] end_of_line_comments
cdef int[:,
    # middle
    :] middle_comment
cdef double[
    # strided
    :,
    # contiguous
    ::1
] contiguous_comments
cdef int[
    ::view.indirect_contiguous, # indirect
    # contiguous
    ::view.contiguous
] access_mode_comments
cdef int[
    : # lower
    :1
] dangling_comment

# A grouped type.
cdef (int) grouped

cdef double complex z
cdef float complex w
