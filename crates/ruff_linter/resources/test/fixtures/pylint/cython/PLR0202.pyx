# not-applicable(cdef, cpdef): rule scope "Checks for the use of a classmethod being made without the decorator"
# PLR0202: no-classmethod-decorator

# Missing classmethod decorator (should fire)
class MyClass:
    def method(cls):  # PLR0202
        return cls
    method = classmethod(method)  # should fire - use @classmethod instead

# Cython: cdef class (note: cdef class doesn't support full decorators like Python class)
cdef class CythonClass:
    def method(cls):  # PLR0202
        return cls
    method = classmethod(method)

# Cython: cpdef method with classmethod wrapper (should fire)
class AnotherClass:
    def cpdef_method(cls):  # PLR0202
        return cls
    cpdef_method = classmethod(cpdef_method)  # should fire

# Cython: cdef function (not a method - rule doesn't apply to free functions)
cdef void cdef_helper():
    pass

# Cython: cdef class with classmethod assignment - should fire
cdef class YetAnotherClass:
    def cpdef_cls_method(cls):  # PLR0202
        return cls
    cpdef_cls_method = classmethod(cpdef_cls_method)
