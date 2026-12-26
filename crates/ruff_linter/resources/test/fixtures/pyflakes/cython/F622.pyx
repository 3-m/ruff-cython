# F622: multiple-starred-expressions
# cython-rejects: "more than 1 starred expression in assignment"

# Baseline Python case: multiple starred expressions
*a, *b, c = (1, 2, 3)  # F622

# Negative case: unpacking with single starred expression
*c, d = [1, 2]

# cdef function case: multiple starred expressions
cdef void test_cdef():
    *a, *b, c = (1, 2, 3)  # F622

# cpdef function case: multiple starred expressions
cpdef void test_cpdef():
    *a, *b, c = (1, 2, 3)  # F622

# cdef class case: multiple starred expressions
cdef class MyClass:
    def test_method(self):
        *a, *b, c = (1, 2, 3)  # F622
