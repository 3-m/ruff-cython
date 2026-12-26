# Python baseline case - should fire
max = 10  # A001

# Python def function case
def python_func():
    id = 42  # A001
    return id

# Cython cdef function case
cdef void cdef_shadow():
    list = 5  # A001
    return

# Cython cpdef function case
cpdef int cpdef_shadow():
    dict = {}  # A001
    return 0

# Cython cdef class case
cdef class MyClass:
    cdef int type
    
    def __init__(self):
        str = "test"  # A001

# Negative case - no shadowing
cdef void no_shadow():
    x = 5
    return


# Methods belong to the attribute namespace, including methods in extension types.
class PythonMethods:
    def bytes(self):  # no diagnostic
        return 1


cdef class ExtensionMethods:
    def bytes(self):  # no diagnostic
        def list():  # A001
            return 1
        return list()

    cdef:
        int dict(self):  # no diagnostic
            return 1

    def assignments(self):
        bytes = 1  # A001
        return bytes
