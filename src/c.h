#define SDL_MAIN_HANDLED 1
#define _GNU_SOURCE 1
#include <SDL2/SDL.h>
#include <SDL2/SDL_vulkan.h>
#include <ft2build.h>
#include FT_FREETYPE_H
#include <zlib.h>
#include <unistd.h>
#include <fcntl.h>
#include <signal.h>
#include <termios.h>
#include <sys/ioctl.h>
#include <sys/wait.h>
#include <sys/types.h>
#include <sys/stat.h>
#include <poll.h>
#include <pty.h>
#include <stdlib.h>
#include <string.h>
#include <errno.h>
#include <time.h>
