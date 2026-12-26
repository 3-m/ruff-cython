import cython

# `cython.*` calls are only exempt in Cython files.
cython.boundscheck(False)  # FBT003
