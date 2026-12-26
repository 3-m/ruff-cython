# Class method with unused argument - should trigger
class MyClass:
    @classmethod
    def classmethod_func(cls, x):  # ARG003
        print("Hello")

# not-applicable(cdef, cpdef): rule scope "Checks for the presence of unused arguments in class method definitions."

# Cdef class with classmethod
cdef class CythonClass:
    @classmethod
    def classmethod_func(cls, x):  # ARG003
        print("Hello from classmethod")
