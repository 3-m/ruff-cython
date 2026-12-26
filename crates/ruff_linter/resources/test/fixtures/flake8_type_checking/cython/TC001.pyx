# TC001: typing-only-first-party-import
# A relative import (`from . import X`) is unambiguously first-party; no project
# configuration is needed for the rule to classify it.

def f():
    from . import TYP001  # TC001

    x: TYP001

# Python negative case: runtime use (should not fire)
def f2():
    from . import TYP001

    print(TYP001)

# Cython cdef function - gap: rule does not report inside cdef
cdef void cdef_func():
    from . import TYP001  # TC001
    x: TYP001

# Cython cpdef function - gap: rule does not report inside cpdef
cpdef void cpdef_func():
    from . import TYP001  # TC001
    y: TYP001

# Cython context: cdef class method
cdef class Example:
    def method(self):
        from . import TYP001  # TC001

        z: TYP001
