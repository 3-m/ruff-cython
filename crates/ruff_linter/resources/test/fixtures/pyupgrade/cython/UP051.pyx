# UP051: deprecated-abc-decorator
# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators."

import abc

# Python baseline case
class Foo(abc.ABC):
    @abc.abstractclassmethod  # UP051
    def class_method(cls, arg1): ...

    @abc.abstractstaticmethod  # UP051
    def static_method(arg1): ...

    @abc.abstractproperty  # UP051
    def prop(self): ...

# Cython context: def method in cdef class with deprecated decorators
cdef class CythonFoo:
    @abc.abstractclassmethod  # UP051
    def class_method(cls, arg1): ...

    @abc.abstractstaticmethod  # UP051
    def static_method(arg1): ...

    @abc.abstractproperty  # UP051
    def prop(self): ...

# Negative case: correct usage
class Bar(abc.ABC):
    @classmethod
    @abc.abstractmethod
    def class_method(cls, arg1): ...

    @staticmethod
    @abc.abstractmethod
    def static_method(arg1): ...

    @property
    @abc.abstractmethod
    def prop(self): ...
