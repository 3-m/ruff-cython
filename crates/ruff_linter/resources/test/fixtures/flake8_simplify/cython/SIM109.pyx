# SIM109: compare-with-tuple
a = 1
b = 2
c = 3

if a == b or a == c:  # SIM109
    pass

# Cython context with C types
cdef void test_sim109():
    cdef int x = 1
    cdef int y = 2
    cdef int z = 3
    if x == y or x == z:  # SIM109
        pass

# Cython cpdef context
cpdef void test_sim109_cpdef():
    cdef int x = 1
    cdef int y = 2
    cdef int z = 3
    if x == y or x == z:  # SIM109
        pass

# Cython cdef class context
cdef class TestClass:
    def method(self):
        cdef int x = 1
        cdef int y = 2
        cdef int z = 3
        if x == y or x == z:  # SIM109
            pass

# Cython context with expressions
def test_sim109_expr():
    a = get_value()
    if a == 1 or a == 2 or a == 3:  # Could flag
        pass

def get_value():
    return 0


# Fused type comparisons select specializations; membership tests are not valid.
ctypedef fused real:
    float
    double


cdef double fused_comparison(real value):
    if real == float or real == double:
        return value
    if float == real or double == real:
        return value
    return 0


import cython as cy

number = cy.fused_type(cy.int, cy.double)


def pure_fused_comparison(value: number):
    return number == cy.int or number == cy.double


def python_type_comparison(value):
    return value == float or value == int


# Imported C entities may be fused types declared in a separate `.pxd`; do not rewrite them.
from libc.stdint cimport int32_t

if int32_t == int or int32_t == float:
    pass


from dtypes cimport numeric_t

if float == numeric_t or numeric_t == float:
    pass


def shadowed_numeric(numeric_t):
    a = 1
    b = 2
    if numeric_t == a or numeric_t == b:  # SIM109
        pass
