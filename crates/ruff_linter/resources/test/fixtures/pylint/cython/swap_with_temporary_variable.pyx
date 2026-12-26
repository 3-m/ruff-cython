import cython

# Swap with temp - should use a, b = b, a
x = 1
y = 2
temp = x  # PLR1712
x = y
y = temp

# Better way
a = 1
b = 2
a, b = b, a

# Exported declarations are part of the C API and must not be removed.
cdef public object exported_temp = x
x = y
y = exported_temp

# Cdef version
cdef void swap_cdef(m, n):
    cdef object t = m  # PLR1712
    m = n
    n = t

# Cpdef version
cpdef void swap_cpdef(object p, object q):
    s = p  # PLR1712
    p = q
    q = s

# Cdef class version
cdef class Swapper:
    cdef void swap_method(self, object x, object y):
        temp = x  # PLR1712
        x = y
        y = temp

# A temporary with a C type converts the value it is assigned, so it can't be replaced by a
# tuple swap.
cdef void swap_typed_cdef():
    cdef int m = 10
    cdef int n = 20
    cdef int t = m
    m = n
    n = t

cpdef void swap_typed_cpdef(int p, int q):
    cdef int s = p
    p = q
    q = s

cdef class TypedSwapper:
    def swap_method(self):
        cdef int x = 1
        cdef int y = 2
        cdef int temp = x
        x = y
        y = temp


@cython.locals(temp=cython.int)
def swap_with_typed_local(p, q):
    temp = p
    p = q
    q = temp


@cython.locals(temp=cython.object)
def swap_with_object_local(p, q):
    temp = p  # PLR1712
    p = q
    q = temp
