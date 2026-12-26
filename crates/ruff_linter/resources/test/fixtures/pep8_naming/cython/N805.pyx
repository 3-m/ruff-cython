# N805: Invalid first argument name for method (should be 'self')

# Python case: wrong first arg in method (should fire)
class MyClass:
    def method(this):  # N805
        pass

# Python case: correct 'self' (should not fire)
class CorrectClass:
    def method(self):
        pass

# Negative case: class methods use 'cls'
class AnotherClass:
    @classmethod
    def method(cls):
        pass

# cdef method in cdef class with wrong first arg - should fire
cdef class CythonClass:
    def cdef_method(this):  # N805
        pass
    
    def cdef_method_ok(self):
        pass

# cpdef method in cdef class with wrong first arg - should fire
cdef class AnotherCythonClass:
    cpdef int cpdef_method(this):  # N805
        return 1
    
    cpdef int cpdef_method_ok(self):
        return 1

# cdef function inside class with wrong first arg - should fire
cdef class YetAnotherClass:
    cdef int cdef_func(this):  # N805
        return 0
    
    cdef int cdef_func_ok(self):
        return 0

# A typed receiver is still the first argument
cdef class TypedReceiverClass:
    cdef int typed_this(TypedReceiverClass this):  # N805
        return 0

    cdef int typed_self(TypedReceiverClass self):
        return 0

# A static method has no receiver
cdef class StaticMethodClass:
    @staticmethod
    cdef int static_ok(int x):
        return x
