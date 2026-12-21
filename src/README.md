# Native implementation

Notebook owns its records and actions. The panel adapter owns protocol
validation and standard I/O. Keep each new action local to the board and
exercise it through the public API in the integration suite.
