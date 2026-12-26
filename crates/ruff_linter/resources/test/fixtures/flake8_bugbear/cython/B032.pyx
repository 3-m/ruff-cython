# Python case: unintentional type annotation
dct = {"a": 1}

dct["b"]: 2  # B032
dct.b: 2  # B032

# Cython case: unintentional type annotation
cdef dict cython_dct = {"a": 1}
cython_dct["b"]: 2  # B032
cython_dct.b: 2  # B032

# OK case: intentional type annotation
typed_dct: dict[str, int] = {"a": 1}
typed_dct["b"] = 2

# OK case: actual assignment
dct["c"] = 3

# Cdef function with unintentional annotation
cdef void cdef_annotation():
    cdef dict d = {}
    d["x"]: 1  # B032
    d.y: 2  # B032

# Cpdef function with unintentional annotation
cpdef void cpdef_annotation():
    cdef dict d = {}
    d["x"]: 1  # B032
    d.y: 2  # B032

# Cdef class with unintentional annotation on local variable
cdef class AnnotationClass:
    cdef dict d
    def set_annot(self):
        cdef dict local_d = {}
        # Non-self attributes are caught by the rule
        local_d["x"]: 1  # B032
        local_d.y: 2  # B032
        # self attributes are skipped by the rule
        self.d["x"]: 1
        self.d.y: 2
