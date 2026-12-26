# not-applicable(cdef, cpdef): rule scope "Checks for methods decorated with `@singledispatch`"
# PLE1519: singledispatch-method

from functools import singledispatch, singledispatchmethod

# Should fire: singledispatch on method
class MyClass:
    @singledispatch  # PLE1519
    def method(self, arg):
        pass

# Should not fire: singledispatch on function
@singledispatch
def my_func(arg):
    pass

# Should not fire: singledispatchmethod on method
class MyClass2:
    @singledispatchmethod
    def method(self, arg):
        pass

# Cython: cdef class with singledispatch method
cdef class CythonClass:
    @singledispatch  # PLE1519
    def method(self, arg):
        pass

# Cython: cdef function (not a method, should not fire)
cdef void cdef_singledispatch_func(arg):
    pass

# Cython: Python class with singledispatch method (should fire)
class AnotherClass:
    @singledispatch  # PLE1519
    def another_method(self, arg):
        pass
    
    # cpdef method - Python-level method decorated with singledispatch (should fire)
    @singledispatch  # PLE1519
    def cpdef_method(self, arg):
        pass
