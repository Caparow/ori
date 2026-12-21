import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class Author implements BaboonGeneratedLatest {
    private readonly _kind: string;
    private readonly _agent: string | undefined;
    private readonly _session: string | undefined;

    constructor(kind: string, agent: string | undefined, session: string | undefined) {
        this._kind = kind
        this._agent = agent
        this._session = session
    }

    public get kind(): string {
        return this._kind;
    }
    public get agent(): string | undefined {
        return this._agent;
    }
    public get session(): string | undefined {
        return this._session;
    }

    public toJSON(): Record<string, unknown> {
        return {
            kind: this._kind,
            agent: this._agent !== undefined ? this._agent : undefined,
            session: this._session !== undefined ? this._session : undefined
        };
    }

    public with(overrides: {kind?: string; agent?: string | undefined; session?: string | undefined}): Author {
        return new Author(
            'kind' in overrides ? overrides.kind! : this._kind,
            'agent' in overrides ? overrides.agent! : this._agent,
            'session' in overrides ? overrides.session! : this._session
        );
    }

    public static fromPlain(obj: {kind: string; agent: string | undefined; session: string | undefined}): Author {
        return new Author(
            obj.kind,
            obj.agent,
            obj.session
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Author.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Author.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Author'
    public baboonTypeIdentifier() {
        return Author.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Author.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Author.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Author.BaboonMinReaderVersions
    }
    public static jsonCodec(): Author_JsonCodec {
        return Author_JsonCodec.instance
    }
    public static binCodec(): Author_UEBACodec {
        return Author_UEBACodec.instance
    }
}

export class Author_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Author): unknown {
        if (this !== Author_JsonCodec.lazyInstance.value) {
          return Author_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "kind": value.kind,
            "agent": value.agent === undefined ? null : value.agent,
            "session": value.session === undefined ? null : value.session,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Author {
        if (this !== Author_JsonCodec .lazyInstance.value) {
            return Author_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Author (
            obj["kind"] as string,
            obj["agent"] === undefined || obj["agent"] === null ? undefined : obj["agent"] === undefined || obj["agent"] === null ? undefined : obj["agent"] as string,
            obj["session"] === undefined || obj["session"] === null ? undefined : obj["session"] === undefined || obj["session"] === null ? undefined : obj["session"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Author_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Author_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Author'
    public baboonTypeIdentifier() {
        return Author_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Author_JsonCodec())
    public static get instance(): Author_JsonCodec {
        return Author_JsonCodec.lazyInstance.value
    }
}

export class Author_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Author, writer: BaboonBinWriter): void {
        if (this !== Author_UEBACodec.lazyInstance.value) {
            Author_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.kind);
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
                if (value.agent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.agent);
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
                if (value.session === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.session);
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
            BinTools.writeString(writer, value.kind);
            if (value.agent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.agent);
            }
            if (value.session === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.session);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Author {
        if (this !== Author_UEBACodec .lazyInstance.value) {
            return Author_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 3);
        if (ctx.useIndices && indexCount !== 3) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const kind = BinTools.readString(reader);
        const agent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const session = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new Author(
            kind,
            agent,
            session,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Author_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Author_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Author'
    public baboonTypeIdentifier() {
        return Author_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Author_UEBACodec())
    public static get instance(): Author_UEBACodec {
        return Author_UEBACodec.lazyInstance.value
    }
}