import os

# SIM112: uncapitalized-environment-variables
HOME = os.environ.get("HOME", "")  # OK: HOME is capitalized
HOME_LOWER = os.environ.get("home", "")  # SIM112

# Cython cdef context
cdef get_env_vars():
    import os
    cdef str path = os.environ.get("PATH", "")  # OK
    cdef str bad = os.environ.get("bad_env", "")  # SIM112
    cdef str home = os.environ.get("home", "")  # SIM112
    return home

# Cython cpdef context
cpdef get_env_vars_cpdef():
    import os
    cdef str path = os.environ.get("PATH", "")  # OK
    cdef str home = os.environ.get("home", "")  # SIM112
    return home

# Cython cdef class context
cdef class EnvGetter:
    def get_home(self):
        import os
        return os.environ.get("home", "")  # SIM112
