import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../../../BaboonSharedRuntime'
import {ArtifactTarget, ArtifactTarget_JsonCodec, ArtifactTarget_UEBACodec} from '../../ArtifactTarget'
import {Author, Author_JsonCodec, Author_UEBACodec} from '../../Author'

export class In implements BaboonGeneratedLatest {
    private readonly _author: Author;
    private readonly _dryRun: boolean;
    private readonly _items: Array<ArtifactTarget>;
    private readonly _keepCurrent: boolean;
    private readonly _project: string;
    private readonly _requestKey: string | undefined;
    private readonly _snapshot: string | undefined;

    constructor(author: Author, dryRun: boolean, items: Array<ArtifactTarget>, keepCurrent: boolean, project: string, requestKey: string | undefined, snapshot: string | undefined) {
        this._author = author
        this._dryRun = dryRun
        this._items = items
        this._keepCurrent = keepCurrent
        this._project = project
        this._requestKey = requestKey
        this._snapshot = snapshot
    }

    public get author(): Author {
        return this._author;
    }
    public get dryRun(): boolean {
        return this._dryRun;
    }
    public get items(): Array<ArtifactTarget> {
        return this._items;
    }
    public get keepCurrent(): boolean {
        return this._keepCurrent;
    }
    public get project(): string {
        return this._project;
    }
    public get requestKey(): string | undefined {
        return this._requestKey;
    }
    public get snapshot(): string | undefined {
        return this._snapshot;
    }

    public toJSON(): Record<string, unknown> {
        return {
            author: this._author,
            dryRun: this._dryRun,
            items: this._items,
            keepCurrent: this._keepCurrent,
            project: this._project,
            requestKey: this._requestKey !== undefined ? this._requestKey : undefined,
            snapshot: this._snapshot !== undefined ? this._snapshot : undefined
        };
    }

    public with(overrides: {author?: Author; dryRun?: boolean; items?: Array<ArtifactTarget>; keepCurrent?: boolean; project?: string; requestKey?: string | undefined; snapshot?: string | undefined}): In {
        return new In(
            'author' in overrides ? overrides.author! : this._author,
            'dryRun' in overrides ? overrides.dryRun! : this._dryRun,
            'items' in overrides ? overrides.items! : this._items,
            'keepCurrent' in overrides ? overrides.keepCurrent! : this._keepCurrent,
            'project' in overrides ? overrides.project! : this._project,
            'requestKey' in overrides ? overrides.requestKey! : this._requestKey,
            'snapshot' in overrides ? overrides.snapshot! : this._snapshot
        );
    }

    public static fromPlain(obj: {author: Author; dryRun: boolean; items: Array<ArtifactTarget>; keepCurrent: boolean; project: string; requestKey: string | undefined; snapshot: string | undefined}): In {
        return new In(
            obj.author,
            obj.dryRun,
            obj.items,
            obj.keepCurrent,
            obj.project,
            obj.requestKey,
            obj.snapshot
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
    public static readonly BaboonTypeIdentifier = 'ori.api/ArtifactService/artifactDelete#in'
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
            "dryRun": value.dryRun,
            "items": Array.from(value.items).map(item => ArtifactTarget_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "keepCurrent": value.keepCurrent,
            "project": value.project,
            "requestKey": value.requestKey === undefined ? null : value.requestKey,
            "snapshot": value.snapshot === undefined ? null : value.snapshot,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): In {
        if (this !== In_JsonCodec .lazyInstance.value) {
            return In_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new In (
            Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
            obj["dryRun"] as boolean,
            (obj["items"] as unknown[]).map(item => ArtifactTarget_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["keepCurrent"] as boolean,
            obj["project"] as string,
            obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] as string,
            obj["snapshot"] === undefined || obj["snapshot"] === null ? undefined : obj["snapshot"] === undefined || obj["snapshot"] === null ? undefined : obj["snapshot"] as string,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/ArtifactService/artifactDelete#in'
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
                
                BinTools.writeBool(buffer, value.dryRun);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.items).length);
            for (const item of value.items) {
                ArtifactTarget_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.keepCurrent);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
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
                if (value.snapshot === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.snapshot);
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
            BinTools.writeBool(writer, value.dryRun);
            BinTools.writeI32(writer, Array.from(value.items).length);
            for (const item of value.items) {
                ArtifactTarget_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeBool(writer, value.keepCurrent);
            BinTools.writeString(writer, value.project);
            if (value.requestKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.requestKey);
            }
            if (value.snapshot === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.snapshot);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In {
        if (this !== In_UEBACodec .lazyInstance.value) {
            return In_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 5);
        if (ctx.useIndices && indexCount !== 5) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const author = Author_UEBACodec.instance.decode(ctx, reader);
        const dryRun = BinTools.readBool(reader);
        const items = Array.from({ length: BinTools.readI32(reader) }, () => ArtifactTarget_UEBACodec.instance.decode(ctx, reader));
        const keepCurrent = BinTools.readBool(reader);
        const project = BinTools.readString(reader);
        const requestKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const snapshot = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new In(
            author,
            dryRun,
            items,
            keepCurrent,
            project,
            requestKey,
            snapshot,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/ArtifactService/artifactDelete#in'
    public baboonTypeIdentifier() {
        return In_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_UEBACodec())
    public static get instance(): In_UEBACodec {
        return In_UEBACodec.lazyInstance.value
    }
}