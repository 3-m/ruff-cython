import abc
from abc import ABC, abstractmethod

# Python case: ABC without abstract method
class Base_1(ABC):  # B024
    def method(self):
        pass

# Cython case: regular class in Cython file
class CythonBase(ABC):  # B024
    def method(self):
        pass

# OK case: with abstractmethod
class Base_2(ABC):
    @abstractmethod
    def method(self):
        pass

# OK case: with abstractmethod
class CythonBaseOK(ABC):
    @abstractmethod
    def method(self):
        pass

# Cdef class - abstract-like but cannot inherit from ABC
# not-applicable(cdef class): cython error "First base of 'CdefABC' is not an extension type"
cdef class CdefClass:
    def method(self):
        pass

# not-applicable(cdef): rule scope "Checks for abstract classes without abstract methods or properties"
# not-applicable(cpdef): rule scope "Checks for abstract classes without abstract methods or properties"
