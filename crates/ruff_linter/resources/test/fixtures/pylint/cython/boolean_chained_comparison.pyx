# Test PLR1716: Boolean chained comparison

# Python with chained boolean comparison
a = 1
b = 2
c = 3
if a < b and b < c:  # PLR1716
    pass

# Cython with C-typed variables
cdef int x = 1
cdef int y = 2
cdef int z = 3
if x < y and y < z:  # PLR1716
    pass

# Cython inside cdef function
cdef void test_comparison():
    cdef int p = 1
    cdef int q = 2
    cdef int r = 3
    if p < q and q < r:  # PLR1716
        pass

# Cython with pointers/C types
cdef int* ptr1 = &x
cdef int* ptr2 = &y
if ptr1 < ptr2 and ptr2 < NULL:  # PLR1716
    pass

# Cython inside cpdef function
cpdef void test_comparison_cpdef():
    cdef int a = 1
    cdef int b = 2
    cdef int c = 3
    if a < b and b < c:  # PLR1716
        pass

# Different operators - or condition (should not fire)
a = 1
b = 2
c = 3
d = 4
if a < b or b < c:
    pass

# Different middle variable (should not fire)
if a < b and c < d:
    pass

# Already chained comparison (should not fire)
if a < b < c:
    pass

# Inside cdef class
cdef class MyClass:
    def check(self):
        if a < b and b < c:  # PLR1716
            pass

# Cdef version of chained comparison
cdef void test_in_cdef():
    cdef int m = 1
    cdef int n = 2
    cdef int o = 3
    if m < n and n < o:  # PLR1716
        pass

# Cpdef version of chained comparison
cpdef bint test_in_cpdef():
    cdef int i = 1
    cdef int j = 2
    cdef int k = 3
    return i < j and j < k  # PLR1716

# Cdef class method with chained comparison
cdef class ComparerClass:
    cpdef bint compare(self, int u, int v, int w):
        return u < v and v < w  # PLR1716
