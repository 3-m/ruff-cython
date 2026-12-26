class Foo:
    def __init__(self):
        self.public_thing = "foo"
        self._private_thing = "bar"

    def public_func(self):
        return self._private_thing  # OK: self access

foo = Foo()
print(foo._private_thing)  # SLF001

# Cython context: class with Cython methods
class CythonStyleFoo:
    def __init__(self):
        self._secret = "hidden"
    
    def access_private(self):
        return self._secret  # OK: self access

# Cython context: cdef class
cdef class CythonClassFoo:
    cdef str _private_attr
    
    def __init__(self):
        self._private_attr = "secret"
    
    def get_private(self):
        return self._private_attr  # OK: self access

# Cython context: accessing private from outside
cdef test_access():
    cdef CythonClassFoo obj = CythonClassFoo()
    cdef str val = obj._private_attr  # SLF001

# cpdef function with external private access
cpdef void cpdef_test():
    cdef CythonClassFoo obj2 = CythonClassFoo()
    x = obj2._private_attr  # SLF001

# cdef class method with external access to another instance
cdef class AnotherCython:
    cdef str _data
    
    def __init__(self):
        self._data = "test"
    
    def check_other(self, other: "AnotherCython"):
        # Access private on parameter (external instance)
        return other._data  # SLF001
