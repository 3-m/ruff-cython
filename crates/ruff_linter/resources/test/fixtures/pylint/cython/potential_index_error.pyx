# Cython construct tests
cdef void test_cdef():
    a = [0, 1, 2][5]  # PLE0643

cpdef void test_cpdef():
    b = [0, 1, 2][5]  # PLE0643

cdef class TestClass:
    def method(self):
        c = [0, 1, 2][5]  # PLE0643

# Test PLE0643: potential-index-error

# Out of bounds access on literal
x = [0, 1, 2][5]  # PLE0643

y = [10, 20, 30][1]  # Valid access

# Valid accesses
z = [0, 1, 2][0]  # no diagnostic
w = [0, 1, 2][2]  # no diagnostic
v = [0, 1, 2][-1]  # no diagnostic
