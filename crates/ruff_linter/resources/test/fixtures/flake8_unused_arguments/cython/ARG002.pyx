# Instance method with unused argument - should trigger
class MyClass:
    def method(self, x):  # ARG002
        print("Hello")

# Cdef standalone function (not a method) - should not trigger for method rule
cdef void cdef_func(int x):
    print("Hello from C")

# Cpdef standalone function (not a method) - should not trigger for method rule
cpdef void cpdef_func(int x):
    print("Hello from cpdef")

# Cdef class instance method with unused argument
cdef class CythonClass:
    def method(self, x):  # ARG002
        print("Hello from cython")
    
    cdef void c_method(self, int x):  # ARG002
        print("Hello from c_method")
    
    cpdef void cpdef_method(self, int x):  # ARG002
        print("Hello from cpdef_method")

    cpdef void on_event(self, int code):
        pass  # no diagnostic

    cdef int compute(self, int x) except -1:
        raise NotImplementedError  # no diagnostic

    @staticmethod
    cdef void static_c_method(int code):  # no diagnostic
        print("Hello from static c method")

# A `cdef` or `cpdef` method of a derived extension type may override a base vtable entry, so its
# signature can't be changed.
cdef class Base:
    cdef void hook(self, int code):  # ARG002
        print("Hello from base hook")

cdef class Derived(Base):
    cdef void hook(self, int code):  # no diagnostic: may override `Base.hook`
        print("Hello from derived hook")

    cpdef void notify(self, int code):  # no diagnostic: may override a base method
        print("Hello from derived notify")

# Methods declared in a class-level `cdef:` block are C methods as well.
cdef class DerivedWithBlock(Base):
    cdef:
        void block_hook(self, int code):  # no diagnostic: may override a base method
            print("Hello from block hook")
