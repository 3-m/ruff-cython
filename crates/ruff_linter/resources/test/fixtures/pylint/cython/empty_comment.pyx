# PLR2044: empty-comment
# Rule applies to all constructs uniformly. An empty comment can't hold a trailing marker,
# so each case is marked from a neighboring line.

# Python baseline
value = 0  #
# ^ PLR2044

# Module-level C declaration
cdef int c_value  #
# ^ PLR2044

# Cdef function
cdef void cdef_func():
    x = 1  #
    # ^ PLR2044
    v = 0
    #
    w = 0  # ^ PLR2044

# Cpdef function
cpdef void cpdef_func():
    y = 2  #
    # ^ PLR2044

# Cdef class with methods
cdef class CythonClass:
    cdef int field  #
    # ^ PLR2044

    def python_method(self):
        z = 3  #
        # ^ PLR2044

    cdef void cdef_method(self):
        a = 4  #
        # ^ PLR2044

    cpdef void cpdef_method(self):
        b = 5  #
        # ^ PLR2044

# Negative case: a comment with text, and an empty line inside a comment block
cdef void negative():
    # This comment has text
    #
    # and continues here
    pass
