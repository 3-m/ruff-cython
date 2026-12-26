# parse_options: {"mode": "cython"}
@decorator
cdef class Extension:
    pass
@first
@second.attribute
@third("argument",
       "continued on the next line")
cpdef int overridable(int x):
    return x
@cython.binding(True)
ctypedef class builtins.list [object PyListObject]:
    pass
@decorator
cdef int module_level_variable
cdef class WithMembers:
    @staticmethod
    def python_method(x):
        return x
    @staticmethod
    cdef int c_method(int x):
        return x
    @property
    def value(self):
        return 1
