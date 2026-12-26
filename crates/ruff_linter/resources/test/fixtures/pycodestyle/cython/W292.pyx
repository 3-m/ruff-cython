# W292: missing-newline-at-end-of-file
# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for files missing a new line at the end of the file"

# Python baseline
x = 1

# cdef function
cdef f_cdef():
    cdef int a = 1
    return a

# cpdef function
cpdef g_cpdef():
    return 1

# cdef class
cdef class C:
    def method(self):
        return 1  # W292