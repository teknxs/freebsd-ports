PORTNAME=		rosemary
DISTVERSION=		0.5.0-643
DISTVERSIONSUFFIX=	-g844e357
CATEGORIES=		emulators

MAINTAINER=	teknxs@mailfence.com
COMMENT=	Hybridized translation layer for macOS applications
WWW=		https://github.com/microlift/rosemary

LICENSE=	GPLv3
LICENSE_FILE=	${WRKSRC}/LICENSE

ONLY_FOR_ARCHS=	amd64

LIB_DEPENDS=	libcurl.so:ftp/curl
RUN_DEPENDS=	libglvnd>0:graphics/libglvnd \
		libxkbcommon>0:x11/libxkbcommon \
		openal-soft>0:audio/openal-soft \
		sdl3>=3.4.0:devel/sdl3 \
		vulkan-loader>0:graphics/vulkan-loader

USES=		cargo pkgconfig

USE_GITHUB=	yes
GH_ACCOUNT=	microlift
GH_PROJECT=	rosemary

CARGO_INSTALL=		no
CARGO_TEST=		no
CARGO_BUILD_ARGS=	--bin rosemary

do-install:
	${INSTALL_PROGRAM} ${CARGO_TARGET_DIR}/release/${PORTNAME} \
	${STAGEDIR}${PREFIX}/bin/${PORTNAME}

PLIST_FILES=	bin/rosemary

.include "Makefile.crates"
.include <bsd.port.mk>
