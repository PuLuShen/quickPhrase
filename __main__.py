def main():
    import argparse
    from quick_phrase.single_instance import SingleInstance
    
    parser = argparse.ArgumentParser(description="快捷短语工具")
    parser.add_argument(
        "-c", "--config",
        type=str,
        default=None,
        help="配置文件路径"
    )
    args = parser.parse_args()
    
    instance = SingleInstance()
    
    if instance.is_already_running():
        instance.notify_existing_instance()
        return
    
    from quick_phrase import run
    run(args.config)


if __name__ == "__main__":
    main()
