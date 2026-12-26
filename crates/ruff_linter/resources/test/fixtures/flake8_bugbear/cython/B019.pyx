import functools
from functools import cache, cached_property, lru_cache

# Python case: instance method with @cache
class Foo:
    @functools.cache  # B019
    def cached_instance_method(self, y):
        return y

# Cython case: cdef class with cached instance method
cdef class CythonFoo:
    @functools.cache  # B019
    def cached_instance_method(self, y):
        return y

    @staticmethod
    @functools.cache  # OK
    def cached_staticmethod(y):
        return y

    @classmethod
    @functools.cache  # OK
    def cached_classmethod(cls, y):
        return y

    def normal_method(self, y):
        return y

# Cython cdef function (not a method)
# not-applicable(cdef): rule scope "decorators on methods"

# Cython cpdef method (decorators not allowed on cpdef)
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators."
