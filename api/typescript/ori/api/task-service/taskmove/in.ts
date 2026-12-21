import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'
import {Author, Author_JsonCodec, Author_UEBACodec} from '../../Author'

export class In implements BaboonGeneratedLatest {
    private readonly _author: Author;
    private readonly _ifRevision: bigint | undefined;
    private readonly _parent: string | undefined;
    private readonly _project: string;
    private readonly _requestKey: string | undefined;
    private readonly _root: boolean | undefined;
    private readonly _task: string;
    private readonly _toProject: string | undefined;

    constructor(author: Author, ifRevision: bigint | undefined, parent: string | undefined, project: string, requestKey: string | undefined, root: boolean | undefined, task: string, toProject: string | undefined) {
        this._author = author
        this._ifRevision = ifRevision
        this._parent = parent
        this._project = project
        this._requestKey = requestKey
        this._root = root
        this._task = task
        this._toProject = toProject
    }

    public get author(): Author {
        return this._author;
    }
    public get ifRevision(): bigint | undefined {
        return this._ifRevision;
    }
    public get parent(): string | undefined {
        return this._parent;
    }
    public get project(): string {
        return this._project;
    }
    public get requestKey(): string | undefined {
        return this._requestKey;
    }
    public get root(): boolean | undefined {
        return this._root;
    }
    public get task(): string {
        return this._task;
    }
    public get toProject(): string | undefined {
        return this._toProject;
    }

    public toJSON(): Record<string, unknown> {
        return {
            author: this._author,
            ifRevision: this._ifRevision !== undefined ? this._ifRevision : undefined,
            parent: this._parent !== undefined ? this._parent : undefined,
            project: this._project,
            requestKey: this._requestKey !== undefined ? this._requestKey : undefined,
            root: this._root !== undefined ? this._root : undefined,
            task: this._task,
            toProject: this._toProject !== undefined ? this._toProject : undefined
        };
    }

    public with(overrides: {author?: Author; ifRevision?: bigint | undefined; parent?: string | undefined; project?: string; requestKey?: string | undefined; root?: boolean | undefined; task?: string; toProject?: string | undefined}): In {
        return new In(
            'author' in overrides ? overrides.author! : this._author,
            'ifRevision' in overrides ? overrides.ifRevision! : this._ifRevision,
            'parent' in overrides ? overrides.parent! : this._parent,
            'project' in overrides ? overrides.project! : this._project,
            'requestKey' in overrides ? overrides.requestKey! : this._requestKey,
            'root' in overrides ? overrides.root! : this._root,
            'task' in overrides ? overrides.task! : this._task,
            'toProject' in overrides ? overrides.toProject! : this._toProject
        );
    }

    public static fromPlain(obj: {author: Author; ifRevision: bigint | undefined; parent: string | undefined; project: string; requestKey: string | undefined; root: boolean | undefined; task: string; toProject: string | undefined}): In {
        return new In(
            obj.author,
            obj.ifRevision,
            obj.parent,
            obj.project,
            obj.requestKey,
            obj.root,
            obj.task,
            obj.toProject
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskMove#in'
    public baboonTypeIdentifier() {
        return In.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return In.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return In.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return In.BaboonMinReaderVersions
    }
    public static jsonCodec(): In_JsonCodec {
        return In_JsonCodec.instance
    }
    public static binCodec(): In_UEBACodec {
        return In_UEBACodec.instance
    }
}

export class In_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: In): unknown {
        if (this !== In_JsonCodec.lazyInstance.value) {
          return In_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "author": Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.author),
            "ifRevision": value.ifRevision === undefined ? null : value.ifRevision.toString(),
            "parent": value.parent === undefined ? null : value.parent,
            "project": value.project,
            "requestKey": value.requestKey === undefined ? null : value.requestKey,
            "root": value.root === undefined ? null : value.root,
            "task": value.task,
            "toProject": value.toProject === undefined ? null : value.toProject,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): In {
        if (this !== In_JsonCodec .lazyInstance.value) {
            return In_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new In (
            Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
            obj["ifRevision"] === undefined || obj["ifRevision"] === null ? undefined : obj["ifRevision"] === undefined || obj["ifRevision"] === null ? undefined : BaboonInt64.read(obj["ifRevision"], "i64/u64"),
            obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] as string,
            obj["project"] as string,
            obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] as string,
            obj["root"] === undefined || obj["root"] === null ? undefined : obj["root"] === undefined || obj["root"] === null ? undefined : obj["root"] as boolean,
            obj["task"] as string,
            obj["toProject"] === undefined || obj["toProject"] === null ? undefined : obj["toProject"] === undefined || obj["toProject"] === null ? undefined : obj["toProject"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskMove#in'
    public baboonTypeIdentifier() {
        return In_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_JsonCodec())
    public static get instance(): In_JsonCodec {
        return In_JsonCodec.lazyInstance.value
    }
}

export class In_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: In, writer: BaboonBinWriter): void {
        if (this !== In_UEBACodec.lazyInstance.value) {
            In_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                Author_UEBACodec.instance.encode(ctx, value.author, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.ifRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.ifRevision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.parent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.parent);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.project);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.requestKey === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.requestKey);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.root === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.root);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.task);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.toProject === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.toProject);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            Author_UEBACodec.instance.encode(ctx, value.author, writer);
            if (value.ifRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.ifRevision);
            }
            if (value.parent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.parent);
            }
            BinTools.writeString(writer, value.project);
            if (value.requestKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.requestKey);
            }
            if (value.root === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.root);
            }
            BinTools.writeString(writer, value.task);
            if (value.toProject === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.toProject);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In {
        if (this !== In_UEBACodec .lazyInstance.value) {
            return In_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 8);
        if (ctx.useIndices && indexCount !== 8) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const author = Author_UEBACodec.instance.decode(ctx, reader);
        const ifRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const parent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const project = BinTools.readString(reader);
        const requestKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const root = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const task = BinTools.readString(reader);
        const toProject = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new In(
            author,
            ifRevision,
            parent,
            project,
            requestKey,
            root,
            task,
            toProject,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskMove#in'
    public baboonTypeIdentifier() {
        return In_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_UEBACodec())
    public static get instance(): In_UEBACodec {
        return In_UEBACodec.lazyInstance.value
    }
}