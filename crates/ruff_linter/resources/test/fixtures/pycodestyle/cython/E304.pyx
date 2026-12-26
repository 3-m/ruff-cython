# E304: blank-line-after-decorator
def deco(f):
    return f


@deco

def f():  # E304
    pass


@deco
def g():
    pass


# cdef version - Cython functions can only use Cython decorators like @cython.boundscheck
cimport cython

@cython.boundscheck(False)

cdef int cdef_f():  # E304
    return 0


@cython.boundscheck(False)
cdef int cdef_g():
    return 0


# cpdef version
@cython.boundscheck(False)

cpdef int cpdef_f():  # E304
    return 0


@cython.boundscheck(False)
cpdef int cpdef_g():
    return 0


# cdef class version
cdef class C:
    @cython.boundscheck(False)

    def method_a(self):  # E304
        pass

    @cython.boundscheck(False)
    def method_b(self):
        pass
