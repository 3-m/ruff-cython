from local cimport Local  # I001
import third_party  # I001
cimport local_defs  # I001
import os  # I001
from libc.stdint cimport uint64_t  # I001
from third_party cimport Thing
import local_module


cdef void c_imports():
    import sys  # I001
    import os
    from third_party import thing


cpdef void cp_imports():
    import sys  # I001
    import os
    from third_party import thing


cdef class Holder:
    def method(self):
        import sys  # I001
        import os
        from third_party import thing

    cdef void c_method(self):
        import sys  # I001
        import os
        from third_party import thing
