# Changelog

## [0.2.0](https://github.com/thundermiracle/osouji/compare/osouji-v0.1.0...osouji-v0.2.0) (2026-12-03)


### Features

* add dev tool caches and Downloads ([cdaa8eb](https://github.com/thundermiracle/osouji/commit/cdaa8ebcac8631c70e7db132253ad05fb7a5ae6d))
* clean up Docker's build cache and the images no container uses ([b2ab49d](https://github.com/thundermiracle/osouji/commit/b2ab49ddc44b96b08dc02b24cd6d5c3ddee8fc7b))
* clean up what Homebrew, Kiro CLI and Chrome leave behind ([230f91a](https://github.com/thundermiracle/osouji/commit/230f91aeb487e36c6d3d5b3ff033d4240c9d2965))
* collapse the sidebar to icons and add a back button ([538753d](https://github.com/thundermiracle/osouji/commit/538753d40f55c85cad032302d6467e13ef0b36fd))
* let apps that need an administrator be picked, and have Finder put them in the Trash ([c683d08](https://github.com/thundermiracle/osouji/commit/c683d08abc9ac16b897c8465d680aca18183761e))
* let the user choose the folders to look for projects in ([2b265e1](https://github.com/thundermiracle/osouji/commit/2b265e1fa9d253bb49a6221eb67dc4f7c90eef62))
* list apps first and sort them by when they were last opened ([8a68687](https://github.com/thundermiracle/osouji/commit/8a68687e94a823968b32427f5902111ee58a05da))
* look for projects in ~/Study too ([51d8ffc](https://github.com/thundermiracle/osouji/commit/51d8ffc14f80e4302351bef9ac82923b7dbfab60))
* scan caches, logs and project build folders and move the chosen ones to the Trash ([6963eaf](https://github.com/thundermiracle/osouji/commit/6963eaf0d7c5ab3d819b5cdb37abed188b5fda6f))
* slide only the page with a two-finger swipe, not the sidebar ([88babcf](https://github.com/thundermiracle/osouji/commit/88babcfa06d28dfd754858fc434b89d370ab553a))
* swipe between pages and slide them in and out ([6580614](https://github.com/thundermiracle/osouji/commit/6580614b0c9c187ac1896a4c08f252e5d90e09ad))
* uninstall apps together with the files they leave in ~/Library ([3c516d7](https://github.com/thundermiracle/osouji/commit/3c516d761ecbf67a44f4c530c62970ec10ef2f9c))


### Bug Fixes

* drop the separator before the Docker card's count, which has no folders before it ([774f112](https://github.com/thundermiracle/osouji/commit/774f112c742316176e4165a5fc44678ca4aa5956))
* read Docker without docker system df, which one broken container makes fail ([9826ad9](https://github.com/thundermiracle/osouji/commit/9826ad96ceaa1344b3e608c0e86c6205326d5966))
* say that the overview's total of junk files leaves out apps ([9f06dcc](https://github.com/thundermiracle/osouji/commit/9f06dccca86fe3fe729e21aed1470e6835ffad03))
