# PLR0914: Too many local variables - default is 15

# Python baseline
def many_locals():  # PLR0914
    a = 1
    b = 2
    c = 3
    d = 4
    e = 5
    f = 6
    g = 7
    h = 8
    i = 9
    j = 10
    k = 11
    l = 12
    m = 13
    n = 14
    o = 15
    p = 16

# Negative case
def ok_locals():
    a = 1
    b = 2

# cdef function
cdef void cdef_many_locals():  # PLR0914
    cdef int a = 1
    cdef int b = 2
    cdef int c = 3
    cdef int d = 4
    cdef int e = 5
    cdef int f = 6
    cdef int g = 7
    cdef int h = 8
    cdef int i = 9
    cdef int j = 10
    cdef int k = 11
    cdef int l = 12
    cdef int m = 13
    cdef int n = 14
    cdef int o = 15
    cdef int p = 16

# cpdef function
cpdef void cpdef_many_locals():  # PLR0914
    cdef int a = 1
    cdef int b = 2
    cdef int c = 3
    cdef int d = 4
    cdef int e = 5
    cdef int f = 6
    cdef int g = 7
    cdef int h = 8
    cdef int i = 9
    cdef int j = 10
    cdef int k = 11
    cdef int l = 12
    cdef int m = 13
    cdef int n = 14
    cdef int o = 15
    cdef int p = 16

# cdef class
cdef class CythonClass:
    def python_method(self):  # PLR0914
        a = 1
        b = 2
        c = 3
        d = 4
        e = 5
        f = 6
        g = 7
        h = 8
        i = 9
        j = 10
        k = 11
        l = 12
        m = 13
        n = 14
        o = 15
        p = 16
    
    cdef void cdef_method(self):  # PLR0914
        cdef int a = 1
        cdef int b = 2
        cdef int c = 3
        cdef int d = 4
        cdef int e = 5
        cdef int f = 6
        cdef int g = 7
        cdef int h = 8
        cdef int i = 9
        cdef int j = 10
        cdef int k = 11
        cdef int l = 12
        cdef int m = 13
        cdef int n = 14
        cdef int o = 15
        cdef int p = 16
    
    cpdef void cpdef_method(self):  # PLR0914
        cdef int a = 1
        cdef int b = 2
        cdef int c = 3
        cdef int d = 4
        cdef int e = 5
        cdef int f = 6
        cdef int g = 7
        cdef int h = 8
        cdef int i = 9
        cdef int j = 10
        cdef int k = 11
        cdef int l = 12
        cdef int m = 13
        cdef int n = 14
        cdef int o = 15
        cdef int p = 16
