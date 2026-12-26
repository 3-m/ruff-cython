# E231: missing-whitespace

# Python baseline
x = [1,2]  # E231
y = [1, 2]

# cdef function
cdef int f(int a,int b):  # E231
    z = [1,2]  # E231
    return a

# cpdef function
cpdef int g(int a,int b):  # E231
    z = [1,2]  # E231
    return a

# cdef class
cdef class C:
    cdef int x
    cdef int y,z  # E231
    
    def method(self):
        w = [1,2]  # E231
        return w


# A memoryview type and a slice spell their axes with `:` and `::1`, and need no space after it.
# The brackets after a `cdef` return type are not type parameters.
ctypedef fused fused_view:
    int[:, ::1]
    float[:, ::1]

def python_function(double[:, ::1] a, strided):
    cdef double[:, ::1] local
    print('strided', strided[::2].is_c_contig())
    pointer = <double[:n]>ptr
    return a[::2], a[1:2, ::3]

cdef char[:] view_function(char[::1] s):
    return s[::2]

cpdef double[:, ::1] cpdef_view_function(double[:, ::1] a, int n):
    return a

cdef class Buffer:
    cdef double[:, ::1] data

    cdef double[:] method(self, double[::1] v):
        return v[::2]

    def python_method(self, double[:, ::1] a):
        return a[::2]

# A real missing space is still reported on the same lines.
cdef double[:] spaced_view_function(double[::1] a,int n):  # E231
    return a[::2]
