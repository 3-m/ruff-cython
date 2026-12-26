cdef class Extension:
    def __python_typo__(self):  # PLW3201
        pass

    def __cython_typo__(self):  # PLW3201
        pass

    def __init__(self):
        pass


# not-applicable(cdef, cpdef): rule scope "detect all methods starting and ending"
cdef int __eq__(int a, int b):
    return a == b


# not-applicable(cdef, cpdef): rule scope "detect all methods starting and ending"
cpdef int __hash__(object x):
    return 0


class RegularClass:
    def __hello__(self):  # PLW3201
        pass
    
    def __init__(self):
        pass


cdef class CdefClassDef:
    def __bad_name__(self):  # PLW3201
        pass
    
    def __valid__(self):  # PLW3201
        pass


# Cython gives a meaning to these special methods of an extension type.
cdef class SpecialMethods:
    def __cinit__(self):
        pass

    def __dealloc__(self):
        pass

    def __getbuffer__(self, Py_buffer *view, int flags):
        pass

    def __releasebuffer__(self, Py_buffer *view):
        pass

    def __richcmp__(self, other, int op):
        return True

    cdef int __cdef_typo__(self):  # PLW3201
        return 0

    cpdef int __cpdef_typo__(self):  # PLW3201
        return 0


# The special methods of Python 2 have no meaning in Cython 3.
cdef class Python2Methods:
    def __nonzero__(self):  # PLW3201
        return True

    def __div__(self, other):  # PLW3201
        return self


# The special methods of an extension type have no meaning in a Python class.
class SpecialMethodsInPythonClass:
    def __cinit__(self):  # PLW3201
        pass

    def __dealloc__(self):  # PLW3201
        pass
