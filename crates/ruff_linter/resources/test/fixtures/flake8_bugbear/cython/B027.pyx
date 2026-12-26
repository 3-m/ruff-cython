import abc
from abc import ABC, abstractmethod

# Python case: empty method without @abstractmethod
class AbstractClass(ABC):
    def empty_1(self):  # B027
        ...

    def empty_2(self):  # B027
        pass

# Cython case: regular class in Cython file
class CythonAbstract(ABC):
    def empty_1(self):  # B027
        ...

    def empty_2(self):  # B027
        pass

# OK case: with @abstractmethod
class OKAbstractClass(ABC):
    @abstractmethod
    def method(self):
        ...

# OK case: non-empty method
class OKClass(ABC):
    def method(self):
        return 42

# Cdef class cannot inherit from ABC in Cython
# not-applicable(cdef class): cython error "First base of 'ClassName' is not an extension type"
# not-applicable(cdef): rule scope "Checks for empty methods in abstract base classes without an abstract"
# not-applicable(cpdef): rule scope "Checks for empty methods in abstract base classes without an abstract"
