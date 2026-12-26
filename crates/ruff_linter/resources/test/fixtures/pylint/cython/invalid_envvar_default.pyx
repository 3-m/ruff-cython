# PLW1508: invalid-envvar-default

import os

# Should fire: default is not string or None
value = os.getenv("FOO", 1)  # PLW1508

# Should fire: default is a list
value2 = os.getenv("BAR", [])  # PLW1508

# Valid: default is string
value3 = os.getenv("BAZ", "default")

# Valid: default is None
value4 = os.getenv("QUX", None)

# Valid: no default
value5 = os.getenv("NODEFAULT")

# Cython case: def function
def cython_getenv():
    # Should fire: invalid default type
    import os
    val = os.getenv("ENV_VAR", 42)  # PLW1508
    
    # Valid: string default
    val2 = os.getenv("ENV_VAR", "default")

# Cython case: cdef function
cdef void cython_cdef_getenv():
    # Should fire: invalid default in cdef function
    cdef object val
    val = os.getenv("CDEF_VAR", 123)  # PLW1508

# Cython case: cpdef function
cpdef void cython_cpdef_getenv():
    # Should fire: invalid default in cpdef function
    cdef object val
    val = os.getenv("CPDEF_VAR", [])  # PLW1508

# Cython case: cdef class method
cdef class EnvVarHandler:
    def get_env_def(self):
        import os
        val = os.getenv("VAR1", 999)  # PLW1508
    
    cpdef void get_env_cpdef(self):
        import os
        val = os.getenv("VAR2", {})  # PLW1508
