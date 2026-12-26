# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators."

# PLE1520: singledispatchmethod-function

from functools import singledispatch, singledispatchmethod

# Python baseline: Should fire: singledispatchmethod on function
@singledispatchmethod  # PLE1520
def my_func(arg):
    pass

# Should not fire: singledispatchmethod on method
class MyClass:
    @singledispatchmethod
    def method(self, arg):
        pass

# Should not fire: singledispatch on function
@singledispatch
def my_func2(arg):
    pass

# Cython: singledispatchmethod on module-level function
@singledispatchmethod  # PLE1520
def my_cython_func(arg):
    pass

# Cython: should not fire: singledispatchmethod on def method in cdef class
cdef class MyCythonClass:
    @singledispatchmethod
    def method(self, arg):
        pass

    # Cython: singledispatchmethod on a function nested in a method of a cdef class
    def factory(self):
        @singledispatchmethod  # PLE1520
        def helper(arg):
            pass
        return helper
