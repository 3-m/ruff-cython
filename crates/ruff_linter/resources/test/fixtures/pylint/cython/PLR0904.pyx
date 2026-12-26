# not-applicable(cdef, cpdef): rule scope "Checks for classes with too many public methods"
# PLR0904: too-many-public-methods
# Python class - triggers with > 20 methods
class Everything:  # PLR0904
    def __init__(self):
        pass

    def method1(self):
        pass

    def method2(self):
        pass

    def method3(self):
        pass

    def method4(self):
        pass

    def method5(self):
        pass

    def method6(self):
        pass

    def method7(self):
        pass

    def method8(self):
        pass

    def method9(self):
        pass

    def method10(self):
        pass

    def method11(self):
        pass

    def method12(self):
        pass

    def method13(self):
        pass

    def method14(self):
        pass

    def method15(self):
        pass

    def method16(self):
        pass

    def method17(self):
        pass

    def method18(self):
        pass

    def method19(self):
        pass

    def method20(self):
        pass

    def method21(self):
        pass


# Cython cdef class - equivalent
cdef class CythonEverything:  # PLR0904
    def __init__(self):
        pass

    def method1(self):
        pass

    def method2(self):
        pass

    def method3(self):
        pass

    def method4(self):
        pass

    def method5(self):
        pass

    def method6(self):
        pass

    def method7(self):
        pass

    def method8(self):
        pass

    def method9(self):
        pass

    def method10(self):
        pass

    def method11(self):
        pass

    def method12(self):
        pass

    def method13(self):
        pass

    def method14(self):
        pass

    def method15(self):
        pass

    def method16(self):
        pass

    def method17(self):
        pass

    def method18(self):
        pass

    def method19(self):
        pass

    def method20(self):
        pass

    def method21(self):
        pass


# Small class - should not trigger
class Small:
    def __init__(self):
        pass

    def method1(self):
        pass

    def method2(self):
        pass


# Cython: cpdef method class - should trigger with > 20 methods
cdef class CythonWithCpdef:  # PLR0904
    cpdef void cpdef_method1(self):
        pass

    cpdef void cpdef_method2(self):
        pass

    cpdef void cpdef_method3(self):
        pass

    cpdef void cpdef_method4(self):
        pass

    cpdef void cpdef_method5(self):
        pass

    cpdef void cpdef_method6(self):
        pass

    cpdef void cpdef_method7(self):
        pass

    cpdef void cpdef_method8(self):
        pass

    cpdef void cpdef_method9(self):
        pass

    cpdef void cpdef_method10(self):
        pass

    cpdef void cpdef_method11(self):
        pass

    cpdef void cpdef_method12(self):
        pass

    cpdef void cpdef_method13(self):
        pass

    cpdef void cpdef_method14(self):
        pass

    cpdef void cpdef_method15(self):
        pass

    cpdef void cpdef_method16(self):
        pass

    cpdef void cpdef_method17(self):
        pass

    cpdef void cpdef_method18(self):
        pass

    cpdef void cpdef_method19(self):
        pass

    cpdef void cpdef_method20(self):
        pass

    cpdef void cpdef_method21(self):
        pass


# Cython: plain `cdef` methods are not Python-visible public methods.
cdef class CythonOnlyCdefMethods:
    cdef void method1(self): pass  # no diagnostic
    cdef void method2(self): pass
    cdef void method3(self): pass
    cdef void method4(self): pass
    cdef void method5(self): pass
    cdef void method6(self): pass
    cdef void method7(self): pass
    cdef void method8(self): pass
    cdef void method9(self): pass
    cdef void method10(self): pass
    cdef void method11(self): pass
    cdef void method12(self): pass
    cdef void method13(self): pass
    cdef void method14(self): pass
    cdef void method15(self): pass
    cdef void method16(self): pass
    cdef void method17(self): pass
    cdef void method18(self): pass
    cdef void method19(self): pass
    cdef void method20(self): pass
    cdef void method21(self): pass


# Cython: `_private` cpdef methods are not counted as public.
cdef class CythonPrivateCpdef:
    cpdef void method1(self): pass  # no diagnostic
    cpdef void method2(self): pass
    cpdef void method3(self): pass
    cpdef void method4(self): pass
    cpdef void method5(self): pass
    cpdef void method6(self): pass
    cpdef void method7(self): pass
    cpdef void method8(self): pass
    cpdef void method9(self): pass
    cpdef void method10(self): pass
    cpdef void method11(self): pass
    cpdef void method12(self): pass
    cpdef void method13(self): pass
    cpdef void method14(self): pass
    cpdef void method15(self): pass
    cpdef void method16(self): pass
    cpdef void method17(self): pass
    cpdef void method18(self): pass
    cpdef void method19(self): pass
    cpdef void method20(self): pass
    cpdef void _private(self): pass
