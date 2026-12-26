# N804: Invalid first argument name for class method (should be 'cls')
# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators."

# Python case: wrong first arg in classmethod (should fire)
class MyClass:
    @classmethod
    def method(klass):  # N804
        pass

# Python case: correct 'cls' (should not fire)
class CorrectClass:
    @classmethod
    def method(cls):
        pass

# Negative case: regular methods are checked with N805
class AnotherClass:
    def method(self):
        pass

# cdef function at module level doesn't support @classmethod decorator
# so we can't test N804 for module-level cdef

# cdef class with classmethod - should fire
cdef class CythonClass:
    @classmethod
    def cdef_classmethod(klass):  # N804
        pass
    
    @classmethod
    def cdef_classmethod_ok(cls):
        pass

# Another cdef class
cdef class AnotherCythonClass:
    def regular_method(self):
        pass
